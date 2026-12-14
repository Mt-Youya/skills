use super::model::{time, Session};
use anyhow::{Context, Result};
use percent_encoding::percent_decode_str;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct Meta {
    pub title: Option<String>,
    pub workspaces: Vec<String>,
}

pub(super) fn metadata(root: &Path) -> Result<BTreeMap<String, Meta>> {
    let mut metas = BTreeMap::new();
    if root.join("conversation_summaries.db").is_file() {
        load_summaries(root, &mut metas)?;
    }
    load_cache(root, &mut metas);
    load_history(root, &mut metas);
    Ok(metas)
}

fn load_summaries(root: &Path, metas: &mut BTreeMap<String, Meta>) -> Result<()> {
    let path = root.join("conversation_summaries.db");
    let connection = Connection::open_with_flags(
        &path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .with_context(|| format!("cannot open {}", path.display()))?;
    let mut statement = connection.prepare(
        "SELECT conversation_id, title, preview, workspace_uris FROM conversation_summaries",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    for row in rows {
        let (id, title, preview, uris) = row?;
        metas.insert(
            id,
            Meta {
                title: pick_title(&title, &preview),
                workspaces: parse_workspace_uris(&uris),
            },
        );
    }
    Ok(())
}

fn load_cache(root: &Path, metas: &mut BTreeMap<String, Meta>) {
    let Ok(bytes) = fs::read(root.join("cache/conversation_metadata.json")) else {
        return;
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return;
    };
    let Some(conversations) = value["conversations"].as_object() else {
        return;
    };
    for (id, entry) in conversations {
        let summary = &entry["summary"];
        let meta = metas.entry(id.clone()).or_default();
        if meta.title.is_none() {
            let title = summary["Title"].as_str().unwrap_or("");
            let preview = summary["Preview"].as_str().unwrap_or("");
            meta.title = pick_title(title, preview);
        }
        if meta.workspaces.is_empty() {
            meta.workspaces = summary["WorkspaceURIs"]
                .as_array()
                .map(|uris| {
                    uris.iter()
                        .filter_map(Value::as_str)
                        .map(workspace_path)
                        .filter(|path| !path.is_empty())
                        .collect()
                })
                .unwrap_or_default();
        }
    }
}

fn load_history(root: &Path, metas: &mut BTreeMap<String, Meta>) {
    let Ok(text) = fs::read_to_string(root.join("history.jsonl")) else {
        return;
    };
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let (Some(id), Some(workspace)) = (
            value["conversationId"].as_str(),
            value["workspace"].as_str(),
        ) else {
            continue;
        };
        if workspace.is_empty() {
            continue;
        }
        let meta = metas.entry(id.to_string()).or_default();
        if !meta.workspaces.iter().any(|path| path == workspace) {
            meta.workspaces.push(workspace.to_string());
        }
    }
}

fn pick_title(title: &str, preview: &str) -> Option<String> {
    let title = title.trim();
    if !title.is_empty() {
        return Some(title.to_string());
    }
    let preview = preview.lines().next().unwrap_or("").trim();
    if preview.is_empty() {
        None
    } else {
        Some(preview.to_string())
    }
}

fn parse_workspace_uris(raw: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(raw)
        .map(|uris| {
            uris.iter()
                .map(|uri| workspace_path(uri))
                .filter(|path| !path.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn workspace_path(uri: &str) -> String {
    let uri = uri.trim();
    if let Some(rest) = uri.strip_prefix("file://") {
        percent_decode_str(rest).decode_utf8_lossy().into_owned()
    } else {
        uri.into()
    }
}

pub(super) fn transcript(dir: &Path) -> Option<PathBuf> {
    [
        dir.join(".system_generated/logs/transcript_full.jsonl"),
        dir.join(".system_generated/logs/transcript.jsonl"),
        dir.join("transcript_full.jsonl"),
        dir.join("transcript.jsonl"),
    ]
    .into_iter()
    .find(|path| path.is_file())
}

pub(super) fn session_id(file: &Path) -> Option<String> {
    let brain = file
        .ancestors()
        .find(|path| path.file_name().is_some_and(|name| name == "brain"))?;
    let rest = file.strip_prefix(brain).ok()?;
    rest.components()
        .next()?
        .as_os_str()
        .to_str()
        .map(String::from)
}

pub(super) fn store_root(file: &Path) -> Option<PathBuf> {
    file.ancestors()
        .find(|path| path.file_name().is_some_and(|name| name == "brain"))
        .and_then(|brain| brain.parent())
        .map(Path::to_path_buf)
}

pub(super) fn store_root_path(path: &Path) -> PathBuf {
    if path.file_name().is_some_and(|name| name == "brain") {
        path.parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| path.to_path_buf())
    } else {
        path.to_path_buf()
    }
}

pub(super) fn row(session: &mut Session, value: &Value, line: usize) {
    let time = time(&value["created_at"]);
    session.stamp(time);
    let content = value["content"].as_str();
    match value["type"].as_str().unwrap_or("") {
        "USER_INPUT" => {
            if let Some(content) = content {
                session.message("user", user_request(content), time, line);
            }
        }
        "PLANNER_RESPONSE" => {
            if let Some(content) = content {
                session.message("assistant", content.to_string(), time, line);
            }
            if let Some(calls) = value["tool_calls"].as_array() {
                for call in calls {
                    let input = call.get("args").unwrap_or(&Value::Null);
                    session.tool(
                        call["name"].as_str().unwrap_or("unknown"),
                        input,
                        time,
                        line,
                    );
                }
            }
        }
        "CONVERSATION_HISTORY" => {}
        "SYSTEM_MESSAGE" | "CHECKPOINT" => {
            if let Some(content) = content {
                session.message("system", content.to_string(), time, line);
            }
        }
        _ => {
            if let Some(content) = content {
                session.message("tool", content.to_string(), time, line);
            }
        }
    }
}

fn user_request(content: &str) -> String {
    const START: &str = "<USER_REQUEST>";
    const END: &str = "</USER_REQUEST>";
    if let Some(start) = content.find(START) {
        let rest = &content[start + START.len()..];
        if let Some(end) = rest.find(END) {
            return rest[..end].trim().to_string();
        }
    }
    content.trim().to_string()
}

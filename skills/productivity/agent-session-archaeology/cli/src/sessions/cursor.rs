use super::extra;
use super::model::{time, Session};
use crate::storage::files;
use anyhow::{Context, Result};
use md5::{Digest, Md5};
use percent_encoding::percent_decode_str;
use rusqlite::{Connection, OpenFlags};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub(super) fn discover(
    roots: &[PathBuf],
    project: &str,
    content: bool,
    id_filter: Option<&str>,
    diagnostics: &mut Vec<Value>,
) -> Vec<Session> {
    let mut stores = Vec::new();
    for root in roots {
        let root = chats_root(root);
        if root.is_file() {
            if root.file_name().is_some_and(|name| name == "store.db") {
                stores.push(root);
            }
        } else if root.exists() {
            match files::walk(&root, 8) {
                Ok(found) => stores.extend(
                    found
                        .into_iter()
                        .filter(|path| path.file_name().is_some_and(|name| name == "store.db")),
                ),
                Err(error) => diagnostics
                    .push(json!({"source":"cursor","path":root,"reason":error.to_string()})),
            }
        }
    }
    stores.sort();
    stores.dedup();
    let candidates = stores.len();
    let mut sessions = Vec::new();
    for store in stores {
        match parse(&store, project, content, id_filter) {
            Ok(Some(session)) => sessions.push(session),
            Ok(None) => {}
            Err(error) => diagnostics.push(json!({
                "source":"cursor",
                "file":store,
                "reason":error.to_string()
            })),
        }
    }
    diagnostics.push(json!({
        "source":"cursor",
        "available":roots.iter().any(|root| chats_root(root).exists()),
        "candidate_files":candidates
    }));
    sessions
}

fn chats_root(path: &Path) -> PathBuf {
    if path.file_name().is_some_and(|name| name == "chats") {
        path.to_path_buf()
    } else if path.join("chats").is_dir() {
        path.join("chats")
    } else {
        path.to_path_buf()
    }
}

fn parse(
    store: &Path,
    project: &str,
    content: bool,
    id_filter: Option<&str>,
) -> Result<Option<Session>> {
    let connection = Connection::open_with_flags(
        store,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .with_context(|| format!("cannot open {}", store.display()))?;
    let meta: Value = match meta(&connection) {
        Ok(value) => value,
        Err(error) if error.to_string().contains("no such table") => return Ok(None),
        Err(error) => return Err(error),
    };
    let agent_id = meta["agentId"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map(String::from)
        .or_else(|| {
            store
                .parent()
                .and_then(|parent| parent.file_name())
                .and_then(|name| name.to_str())
                .map(String::from)
        })
        .unwrap_or_else(|| "cursor-session".into());
    let mut session = Session::new("cursor", agent_id, store.to_path_buf());
    if id_filter.is_some_and(|wanted| wanted != session.id) {
        return Ok(None);
    }
    let started = time(&meta["createdAt"]);
    session.stamp(started);
    session.title = meta["name"]
        .as_str()
        .filter(|name| !name.trim().is_empty())
        .map(String::from);

    let mut blob_rows = Vec::new();
    let mut statement = connection.prepare("SELECT rowid, data FROM blobs ORDER BY rowid")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        blob_rows.push((row.get::<_, i64>(0)?, row.get::<_, Vec<u8>>(1)?));
    }
    let hash = workspace_hash(store);
    let mut candidates = BTreeSet::new();
    let mut user_info = None;
    let mut last_row = 0usize;
    for (rowid, data) in &blob_rows {
        last_row = last_row.max(*rowid as usize);
        for candidate in path_candidates(data) {
            candidates.insert(candidate);
        }
        let Ok(value) = serde_json::from_slice::<Value>(data) else {
            continue;
        };
        let role = value["role"].as_str().unwrap_or("");
        if role.is_empty() {
            continue;
        }
        let (text, calls) = extract_content(&value["content"]);
        if role == "user" {
            if user_info.is_none() && text.contains("Workspace Path:") {
                user_info = Some(text.clone());
            }
            if let Some(text) = user_prompt(&text) {
                session.message("user", text, started, *rowid as usize);
            }
        } else if role == "assistant" {
            session.message("assistant", text, started, *rowid as usize);
            for call in calls {
                let name = call["toolName"]
                    .as_str()
                    .or_else(|| call["name"].as_str())
                    .unwrap_or("unknown");
                let input = call
                    .get("args")
                    .or_else(|| call.get("input"))
                    .unwrap_or(&call);
                session.tool(name, input, started, *rowid as usize);
            }
        } else if role == "tool" && !text.is_empty() {
            session.message("tool", text, started, *rowid as usize);
        }
    }
    let mut workspace = meta["currentPlanUri"]
        .as_str()
        .and_then(workspace_from_plan);
    if workspace.is_none() {
        if let Some(hash) = &hash {
            workspace = workspace_by_md5(hash, &candidates);
        }
    }
    if workspace.is_none() {
        workspace = user_info.as_deref().and_then(workspace_from_user_info);
    }
    session.cwd = workspace;
    session.original_lines = last_row;
    session.note = Some(
        "Cursor SQLite message coordinates are blobs rowid values, not transcript text lines"
            .into(),
    );
    Ok(extra::accept(session, project, content, id_filter))
}

fn meta(connection: &Connection) -> Result<Value> {
    let raw: String =
        connection.query_row("SELECT value FROM meta WHERE key = '0'", [], |row| {
            row.get(0)
        })?;
    if let Ok(bytes) = decode_hex(&raw) {
        if let Ok(value) = serde_json::from_slice(&bytes) {
            return Ok(value);
        }
    }
    Ok(serde_json::from_str(&raw)?)
}

fn decode_hex(text: &str) -> Result<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        anyhow::bail!("not hex");
    }
    (0..text.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&text[index..index + 2], 16)
                .with_context(|| format!("invalid hex byte at {index}"))
        })
        .collect()
}

fn extract_content(content: &Value) -> (String, Vec<Value>) {
    if let Some(text) = content.as_str() {
        return (text.to_string(), Vec::new());
    }
    let Some(items) = content.as_array() else {
        return (String::new(), Vec::new());
    };
    let mut texts = Vec::new();
    let mut calls = Vec::new();
    for item in items {
        match item["type"].as_str().unwrap_or("") {
            "text" => {
                if let Some(text) = item["text"].as_str() {
                    texts.push(text);
                }
            }
            "tool-call" => calls.push(item.clone()),
            _ => {}
        }
    }
    (texts.join("\n"), calls)
}

fn user_prompt(text: &str) -> Option<String> {
    if let Some(open) = text.find("<user_query>") {
        let rest = &text[open + "<user_query>".len()..];
        return Some(
            rest.find("</user_query>")
                .map(|end| rest[..end].trim().to_string())
                .unwrap_or_else(|| rest.trim().to_string()),
        );
    }
    let trimmed = text.trim_start();
    if ["<user_info>", "<system_reminder>", "<attached_files>"]
        .iter()
        .any(|tag| trimmed.starts_with(tag))
    {
        None
    } else {
        Some(text.to_string())
    }
}

fn workspace_hash(store: &Path) -> Option<String> {
    let agent = store.parent()?;
    let parent = agent.parent()?.file_name()?.to_str()?;
    if parent.len() == 32 && parent.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Some(parent.to_string())
    } else {
        None
    }
}

fn workspace_from_plan(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    let end = rest.find("/.cursor/")?;
    if end == 0 {
        return None;
    }
    percent_decode_str(&rest[..end])
        .decode_utf8()
        .ok()
        .map(|path| path.into_owned())
}

fn workspace_from_user_info(text: &str) -> Option<String> {
    let rest = &text[text.find("Workspace Path:")? + "Workspace Path:".len()..];
    let rest = rest.trim_start();
    let end = rest.find(['\r', '\n', '<']).unwrap_or(rest.len());
    let candidate = rest[..end].trim();
    candidate.starts_with('/').then(|| candidate.to_string())
}

fn workspace_by_md5(hash: &str, candidates: &BTreeSet<String>) -> Option<String> {
    let mut best: Option<String> = None;
    let mut seen = BTreeSet::new();
    for candidate in candidates {
        let mut path = Path::new(candidate);
        loop {
            let text = path.to_str()?;
            if seen.insert(text.to_string())
                && md5_hex(text).eq_ignore_ascii_case(hash)
                && best.as_deref().is_none_or(|value| text.len() > value.len())
            {
                best = Some(text.to_string());
            }
            let Some(parent) = path.parent() else {
                break;
            };
            if parent == path {
                break;
            }
            path = parent;
        }
    }
    best
}

fn md5_hex(text: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn path_candidates(data: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut index = 0usize;
    while index < data.len() {
        if data[index] == b'/' && (index == 0 || !path_char(data[index - 1])) {
            let start = index;
            let mut end = index + 1;
            while end < data.len() && path_char(data[end]) && end - start < 4096 {
                end += 1;
            }
            if end - start > 2 {
                if let Ok(text) = std::str::from_utf8(&data[start..end]) {
                    if text.matches('/').count() >= 2 {
                        found.push(text.to_string());
                    }
                }
            }
            index = end;
        } else {
            index += 1;
        }
    }
    found
}

fn path_char(byte: u8) -> bool {
    (0x21..0x7f).contains(&byte)
        && !matches!(
            byte,
            b'"' | b'\'' | b'<' | b'>' | b'(' | b')' | b'[' | b']' | b',' | b';'
        )
}

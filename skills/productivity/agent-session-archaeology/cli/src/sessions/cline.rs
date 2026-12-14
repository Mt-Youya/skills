use super::extra;
use super::model::{flatten, time, Session};
use crate::storage::files;
use anyhow::Result;
use rusqlite::{Connection, OpenFlags};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default, Clone)]
struct Meta {
    cwd: Option<String>,
    title: Option<String>,
    started_at: Option<i64>,
    ended_at: Option<i64>,
}

pub(super) fn discover(
    roots: &[PathBuf],
    project: &str,
    content: bool,
    id_filter: Option<&str>,
    diagnostics: &mut Vec<Value>,
) -> Vec<Session> {
    let mut sessions = Vec::new();
    let mut candidates = 0usize;
    let mut available = false;
    for raw in roots {
        let root = data_root(raw);
        if !root.exists() {
            continue;
        }
        available = true;
        let db = root.join("db/sessions.db");
        let (db_meta, db_count) = if db.is_file() {
            match load_session_db(&db) {
                Ok(meta) => {
                    let count = meta.len();
                    (meta, count)
                }
                Err(error) => {
                    diagnostics.push(json!({
                        "source":"cline",
                        "path":db,
                        "reason":error.to_string()
                    }));
                    (BTreeMap::new(), 0)
                }
            }
        } else {
            (BTreeMap::new(), 0)
        };
        candidates += db_count;
        let session_dir = root.join("sessions");
        if session_dir.is_dir() {
            match files::walk(&session_dir, 3) {
                Ok(found) => {
                    for path in found.into_iter().filter(|path| {
                        path.file_name()
                            .is_some_and(|name| name.to_string_lossy().ends_with(".messages.json"))
                    }) {
                        candidates += 1;
                        match load_messages_file(&path, &db_meta, project, content, id_filter) {
                            Ok(Some(session)) => sessions.push(session),
                            Ok(None) => {}
                            Err(error) => diagnostics.push(json!({
                                "source":"cline",
                                "file":path,
                                "reason":error.to_string()
                            })),
                        }
                    }
                }
                Err(error) => diagnostics
                    .push(json!({"source":"cline","path":session_dir,"reason":error.to_string()})),
            }
        }
        let task_root = root.join("tasks");
        if task_root.is_dir() {
            let history = task_history(&root);
            if let Ok(entries) = fs::read_dir(&task_root) {
                for entry in entries.flatten() {
                    let task = entry.path();
                    let history_file = task.join("api_conversation_history.json");
                    if !task.is_dir() || !history_file.is_file() {
                        continue;
                    }
                    candidates += 1;
                    let id = entry.file_name().to_string_lossy().into_owned();
                    match load_legacy_history(
                        &history_file,
                        &id,
                        history.get(&id),
                        project,
                        content,
                        id_filter,
                    ) {
                        Ok(Some(session)) => sessions.push(session),
                        Ok(None) => {}
                        Err(error) => diagnostics.push(json!({
                            "source":"cline",
                            "file":history_file,
                            "reason":error.to_string()
                        })),
                    }
                }
            }
        }
    }
    diagnostics.push(json!({
        "source":"cline",
        "available":available,
        "candidate_files":candidates
    }));
    sessions
}

fn data_root(path: &Path) -> PathBuf {
    if path
        .file_name()
        .is_some_and(|name| name == "sessions" || name == "tasks")
    {
        return path.parent().unwrap_or(path).to_path_buf();
    }
    if path.join("data").is_dir() {
        return path.join("data");
    }
    path.to_path_buf()
}

fn load_session_db(path: &Path) -> Result<BTreeMap<String, Meta>> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    if !table_exists(&connection, "sessions")? {
        return Ok(BTreeMap::new());
    }
    let mut statement = connection.prepare("SELECT * FROM sessions")?;
    let names: Vec<String> = statement
        .column_names()
        .map(|name| name.to_string())
        .collect();
    let mut rows = statement.query([])?;
    let mut metas = BTreeMap::new();
    while let Some(row) = rows.next()? {
        let index = |name: &str| names.iter().position(|column| column == name);
        let string = |name: &str| -> Option<String> {
            index(name).and_then(|i| row.get::<_, Option<String>>(i).ok().flatten())
        };
        let Some(id) = string("session_id") else {
            continue;
        };
        let metadata = string("metadata_json")
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .unwrap_or(Value::Null);
        metas.insert(
            id,
            Meta {
                cwd: string("cwd").filter(|path| !path.is_empty()),
                title: string("title")
                    .filter(|title| !title.trim().is_empty())
                    .or_else(|| {
                        metadata["title"]
                            .as_str()
                            .filter(|title| !title.trim().is_empty())
                            .map(String::from)
                    }),
                started_at: index("started_at")
                    .and_then(|i| row.get::<_, Option<String>>(i).ok().flatten())
                    .and_then(|text| time(&Value::String(text))),
                ended_at: index("ended_at")
                    .and_then(|i| row.get::<_, Option<String>>(i).ok().flatten())
                    .and_then(|text| time(&Value::String(text))),
            },
        );
    }
    Ok(metas)
}

fn load_messages_file(
    path: &Path,
    metadata: &BTreeMap<String, Meta>,
    project: &str,
    content: bool,
    id_filter: Option<&str>,
) -> Result<Option<Session>> {
    let value: Value = serde_json::from_slice(&fs::read(path)?)?;
    let stem = path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".messages.json"))
        .unwrap_or_default();
    let id = value["sessionId"]
        .as_str()
        .filter(|id| !id.is_empty())
        .unwrap_or(stem)
        .to_string();
    let manifest_path = path.parent().unwrap_or(path).join(format!("{id}.json"));
    let manifest: Value = fs::read(&manifest_path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Value::Null);
    let meta = metadata.get(&id);
    let mut session = Session::new("cline", id, path.to_path_buf());
    session.cwd = meta.and_then(|meta| meta.cwd.clone()).or_else(|| {
        ["cwd", "workspace_root"]
            .iter()
            .find_map(|key| manifest[key].as_str().filter(|path| !path.is_empty()))
            .map(String::from)
    });
    session.title = meta.and_then(|meta| meta.title.clone()).or_else(|| {
        manifest["metadata"]["title"]
            .as_str()
            .filter(|title| !title.trim().is_empty())
            .map(String::from)
    });
    session.stamp(meta.and_then(|meta| meta.started_at));
    session.stamp(meta.and_then(|meta| meta.ended_at));
    session.stamp(time(&manifest["started_at"]));
    session.stamp(time(&manifest["ended_at"]));
    session.stamp(time(&value["updated_at"]));
    if let Some(messages) = value["messages"].as_array() {
        for (index, message) in messages.iter().enumerate() {
            let line = index + 1;
            let message_time = time(&message["ts"]).or(session.ended_at);
            session.stamp(message_time);
            emit_message(
                &mut session,
                message["role"].as_str().unwrap_or(""),
                &message["content"],
                message_time,
                line,
            );
        }
        session.original_lines = messages.len();
    }
    session.note =
        Some("Cline JSON message coordinates are messages[] indexes, not file line numbers".into());
    Ok(extra::accept(session, project, content, id_filter))
}

fn task_history(root: &Path) -> BTreeMap<String, Meta> {
    let mut result = BTreeMap::new();
    let Ok(bytes) = fs::read(root.join("state/taskHistory.json")) else {
        return result;
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return result;
    };
    let Some(entries) = value.as_array() else {
        return result;
    };
    for entry in entries {
        let Some(id) = entry["id"].as_str() else {
            continue;
        };
        result.insert(
            id.to_string(),
            Meta {
                cwd: entry["cwdOnTaskInitialization"]
                    .as_str()
                    .filter(|cwd| !cwd.is_empty())
                    .map(String::from),
                title: entry["task"]
                    .as_str()
                    .filter(|title| !title.trim().is_empty())
                    .map(String::from),
                started_at: None,
                ended_at: time(&entry["ts"]),
            },
        );
    }
    result
}

fn load_legacy_history(
    path: &Path,
    id: &str,
    meta: Option<&Meta>,
    project: &str,
    content: bool,
    id_filter: Option<&str>,
) -> Result<Option<Session>> {
    let value: Value = serde_json::from_slice(&fs::read(path)?)?;
    let messages = value.as_array().or_else(|| value["messages"].as_array());
    let Some(messages) = messages else {
        return Ok(None);
    };
    let mut session = Session::new("cline", id.into(), path.to_path_buf());
    if let Some(meta) = meta {
        session.cwd = meta.cwd.clone();
        session.title = meta.title.clone();
        session.stamp(meta.started_at);
        session.stamp(meta.ended_at);
    }
    for (index, message) in messages.iter().enumerate() {
        let line = index + 1;
        let message_time = time(&message["ts"]);
        session.stamp(message_time);
        emit_message(
            &mut session,
            message["role"].as_str().unwrap_or(""),
            &message["content"],
            message_time,
            line,
        );
    }
    session.original_lines = messages.len();
    session.note = Some("Cline task history message coordinates are messages[] indexes".into());
    Ok(extra::accept(session, project, content, id_filter))
}

fn emit_message(
    session: &mut Session,
    role: &str,
    content: &Value,
    time: Option<i64>,
    line: usize,
) {
    if let Some(text) = content.as_str() {
        if !text.is_empty() && matches!(role, "user" | "assistant" | "tool" | "system") {
            session.message(role, text.to_string(), time, line);
        }
        return;
    }
    let Some(blocks) = content.as_array() else {
        return;
    };
    let mut texts = Vec::new();
    for block in blocks {
        if block["type"] == "text" {
            if let Some(text) = block["text"].as_str() {
                texts.push(text);
            }
        }
    }
    if !texts.is_empty() && matches!(role, "user" | "assistant" | "tool" | "system") {
        session.message(role, texts.join("\n"), time, line);
    }
    for block in blocks {
        match block["type"].as_str().unwrap_or("") {
            "tool_use" | "tool-call" => session.tool(
                block["name"]
                    .as_str()
                    .or_else(|| block["toolName"].as_str())
                    .unwrap_or("unknown"),
                block.get("input").unwrap_or(&Value::Null),
                time,
                line,
            ),
            "tool_result" => {
                let nested = &block["content"];
                let text = nested
                    .as_str()
                    .map(String::from)
                    .unwrap_or_else(|| flatten(nested));
                if !text.is_empty() {
                    session.message("tool", text, time, line);
                }
            }
            _ => {}
        }
    }
}

fn table_exists(connection: &Connection, table: &str) -> Result<bool> {
    let mut statement =
        connection.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name=?1")?;
    Ok(statement.query_row([table], |_| Ok(())).is_ok())
}

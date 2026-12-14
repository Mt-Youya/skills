use super::model::{flatten, Session};
use super::{extra, read};
use crate::storage::files;
use anyhow::{Context, Result};
use chrono::DateTime;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags, Row};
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
    let mut output = BTreeMap::new();
    let mut candidates = 0usize;
    let mut available = false;
    for raw in roots {
        let home = home_root(raw);
        if !home.exists() {
            continue;
        }
        available = true;
        let mut metadata = BTreeMap::new();
        let db = home.join("state.db");
        if db.is_file() {
            match load_db(&db, project, content, id_filter, &mut metadata, &mut output) {
                Ok(found) => candidates += found,
                Err(error) => diagnostics.push(json!({
                    "source":"hermes",
                    "path":db,
                    "reason":error.to_string()
                })),
            }
        }
        let directory = home.join("sessions");
        if !directory.is_dir() {
            continue;
        }
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                diagnostics.push(json!({
                    "source":"hermes",
                    "path":directory,
                    "reason":error.to_string()
                }));
                continue;
            }
        };
        for entry in entries.flatten() {
            if !entry
                .file_type()
                .map(|kind| kind.is_file())
                .unwrap_or(false)
            {
                continue;
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".jsonl") {
                candidates += 1;
                match load_jsonl(&path, &metadata, project, content, id_filter) {
                    Ok(Some(session)) => add(&mut output, session),
                    Ok(None) => {}
                    Err(error) => diagnostics.push(json!({
                        "source":"hermes",
                        "file":path,
                        "reason":error.to_string()
                    })),
                }
            } else if name.starts_with("session_") && name.ends_with(".json") {
                candidates += 1;
                match load_snapshot(&path, &metadata, project, content, id_filter) {
                    Ok(Some(session)) => add(&mut output, session),
                    Ok(None) => {}
                    Err(error) => diagnostics.push(json!({
                        "source":"hermes",
                        "file":path,
                        "reason":error.to_string()
                    })),
                }
            }
        }
    }
    diagnostics.push(json!({
        "source":"hermes",
        "available":available,
        "candidate_files":candidates
    }));
    output.into_values().collect()
}

fn home_root(path: &Path) -> PathBuf {
    if path
        .file_name()
        .is_some_and(|name| name == "sessions" || name == "state.db")
    {
        path.parent().unwrap_or(path).to_path_buf()
    } else {
        path.to_path_buf()
    }
}

fn add(output: &mut BTreeMap<String, Session>, session: Session) {
    let replace = output
        .get(&session.id)
        .is_none_or(|existing| existing.messages.len() < session.messages.len());
    if replace {
        output.insert(session.id.clone(), session);
    }
}

fn load_db(
    path: &Path,
    project: &str,
    content: bool,
    id_filter: Option<&str>,
    metadata: &mut BTreeMap<String, Meta>,
    output: &mut BTreeMap<String, Session>,
) -> Result<usize> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .with_context(|| format!("cannot open {}", path.display()))?;
    let mut statement = connection.prepare("SELECT * FROM sessions")?;
    let names: Vec<String> = statement
        .column_names()
        .map(|name| name.to_string())
        .collect();
    let mut rows = statement.query([])?;
    let mut count = 0usize;
    while let Some(row) = rows.next()? {
        let index = |name: &str| names.iter().position(|column| column == name);
        let string = |name: &str| -> Option<String> {
            index(name).and_then(|i| row.get::<_, Option<String>>(i).ok().flatten())
        };
        let Some(id) = string("id") else {
            continue;
        };
        count += 1;
        let cwd = string("cwd")
            .filter(|path| !path.is_empty())
            .or_else(|| string("git_repo_root").filter(|path| !path.is_empty()));
        let title = string("title").filter(|title| !title.trim().is_empty());
        let started = index("started_at").and_then(|i| db_time(row, i));
        let ended = index("ended_at").and_then(|i| db_time(row, i));
        metadata.insert(
            id.clone(),
            Meta {
                cwd: cwd.clone(),
                title: title.clone(),
                started_at: started,
                ended_at: ended,
            },
        );
        if id_filter.is_some_and(|wanted| wanted != id) {
            continue;
        }
        if !content
            && !cwd
                .as_deref()
                .is_some_and(|path| files::within(path, project))
        {
            continue;
        }
        let mut session = Session::new("hermes", id.clone(), path.to_path_buf());
        session.cwd = cwd;
        session.title = title;
        session.stamp(started);
        session.stamp(ended);
        append_db_messages(&connection, &id, &mut session)?;
        session.note = Some(
            "Hermes SQLite messages use messages.id as their row coordinate, not a text line"
                .into(),
        );
        if let Some(session) = extra::accept(session, project, content, id_filter) {
            add(output, session);
        }
    }
    Ok(count)
}

fn append_db_messages(connection: &Connection, id: &str, session: &mut Session) -> Result<()> {
    let mut statement = connection
        .prepare("SELECT * FROM messages WHERE session_id = ?1 ORDER BY timestamp, id")?;
    let names: Vec<String> = statement
        .column_names()
        .map(|name| name.to_string())
        .collect();
    let mut rows = statement.query([id])?;
    let mut last = 0usize;
    while let Some(row) = rows.next()? {
        let index = |name: &str| names.iter().position(|column| column == name);
        let string = |name: &str| -> Option<String> {
            index(name).and_then(|i| row.get::<_, Option<String>>(i).ok().flatten())
        };
        let line = index("id")
            .and_then(|i| row.get::<_, Option<i64>>(i).ok().flatten())
            .unwrap_or(0) as usize;
        last = last.max(line);
        let time = index("timestamp").and_then(|i| db_time(row, i));
        let role = string("role").unwrap_or_default();
        let content = text_of_content(&string("content").unwrap_or_default());
        let calls = string("tool_calls");
        emit(session, &role, &content, calls.as_deref(), time, line);
    }
    session.original_lines = last;
    Ok(())
}

fn load_jsonl(
    path: &Path,
    metadata: &BTreeMap<String, Meta>,
    project: &str,
    content: bool,
    id_filter: Option<&str>,
) -> Result<Option<Session>> {
    let id = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut session = Session::new("hermes", id.clone(), path.to_path_buf());
    apply_meta(&mut session, metadata.get(&id));
    let mut reader = read::input(path)?;
    let mut line = String::new();
    let mut number = 0usize;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        number += 1;
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(_) => {
                session.parse_errors.push(number);
                continue;
            }
        };
        let time = message_time(&value["timestamp"]);
        session.stamp(time);
        emit_json(&mut session, &value, time, number);
    }
    session.original_lines = number;
    Ok(extra::accept(session, project, content, id_filter))
}

fn load_snapshot(
    path: &Path,
    metadata: &BTreeMap<String, Meta>,
    project: &str,
    content: bool,
    id_filter: Option<&str>,
) -> Result<Option<Session>> {
    let value: Value = serde_json::from_slice(&fs::read(path)?)?;
    let stem = path
        .file_stem()
        .map(|stem| {
            stem.to_string_lossy()
                .trim_start_matches("session_")
                .to_string()
        })
        .unwrap_or_default();
    let id = value["session_id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map(String::from)
        .unwrap_or(stem);
    let mut session = Session::new("hermes", id.clone(), path.to_path_buf());
    apply_meta(&mut session, metadata.get(&id));
    session.title = value["title"]
        .as_str()
        .filter(|title| !title.trim().is_empty())
        .map(String::from)
        .or(session.title);
    if session.cwd.is_none() {
        session.cwd = ["cwd", "workspace", "git_repo_root"]
            .iter()
            .find_map(|key| value[key].as_str().filter(|path| !path.is_empty()))
            .map(String::from);
    }
    session.stamp(message_time(&value["session_start"]));
    session.stamp(message_time(&value["last_updated"]));
    if let Some(messages) = value["messages"].as_array() {
        for (index, message) in messages.iter().enumerate() {
            let time = message_time(&message["timestamp"]);
            session.stamp(time);
            emit_json(&mut session, message, time, index + 1);
        }
        session.original_lines = messages.len();
    }
    session.note = Some(
        "Hermes snapshot message coordinates are messages[] indexes, not file line numbers".into(),
    );
    Ok(extra::accept(session, project, content, id_filter))
}

fn apply_meta(session: &mut Session, meta: Option<&Meta>) {
    if let Some(meta) = meta {
        if session.cwd.is_none() {
            session.cwd = meta.cwd.clone();
        }
        if session.title.is_none() {
            session.title = meta.title.clone();
        }
        session.stamp(meta.started_at);
        session.stamp(meta.ended_at);
    }
}

fn emit_json(session: &mut Session, value: &Value, time: Option<i64>, line: usize) {
    let role = value["role"].as_str().unwrap_or("");
    let content = value["content"]
        .as_str()
        .map(text_of_content)
        .unwrap_or_else(|| flatten(&value["content"]));
    let calls = value.get("tool_calls");
    match role {
        "user" => session.message("user", content, time, line),
        "assistant" => {
            session.message("assistant", content, time, line);
            if let Some(calls) = calls {
                emit_calls(session, calls, time, line);
            }
        }
        "tool" => session.message("tool", content, time, line),
        "system" => session.message("system", content, time, line),
        _ => {
            if !content.is_empty() {
                session.message("system", format!("[{role}] {content}"), time, line);
            }
        }
    }
}

fn emit(
    session: &mut Session,
    role: &str,
    content: &str,
    calls: Option<&str>,
    time: Option<i64>,
    line: usize,
) {
    match role {
        "assistant" => {
            session.message("assistant", content.to_string(), time, line);
            if let Some(calls) = calls {
                if let Ok(value) = serde_json::from_str::<Value>(calls) {
                    emit_calls(session, &value, time, line);
                }
            }
        }
        "user" => session.message("user", content.to_string(), time, line),
        "tool" => session.message("tool", content.to_string(), time, line),
        "system" => session.message("system", content.to_string(), time, line),
        _ => {
            if !content.is_empty() {
                session.message("system", format!("[{role}] {content}"), time, line);
            }
        }
    }
}

fn emit_calls(session: &mut Session, raw: &Value, time: Option<i64>, line: usize) {
    if let Some(text) = raw.as_str() {
        if let Ok(value) = serde_json::from_str::<Value>(text) {
            emit_calls(session, &value, time, line);
        }
        return;
    }
    let Some(calls) = raw.as_array() else {
        return;
    };
    for call in calls {
        let name = call["function"]["name"]
            .as_str()
            .or_else(|| call["name"].as_str())
            .unwrap_or("unknown");
        let arguments = call
            .get("function")
            .and_then(|function| function.get("arguments"))
            .or_else(|| call.get("arguments"))
            .or_else(|| call.get("input"))
            .unwrap_or(&Value::Null);
        let arguments = arguments
            .as_str()
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_else(|| arguments.clone());
        session.tool(name, &arguments, time, line);
    }
}

fn text_of_content(raw: &str) -> String {
    if raw.trim_start().starts_with(['[', '{']) {
        if let Ok(value) = serde_json::from_str::<Value>(raw) {
            if let Some(text) = value.as_str() {
                return text.to_string();
            }
            let text = flatten(&value);
            if !text.is_empty() {
                return text;
            }
        }
    }
    raw.to_string()
}

fn message_time(value: &Value) -> Option<i64> {
    if let Some(number) = value.as_f64() {
        return Some(units(number));
    }
    let text = value.as_str()?.trim();
    if let Ok(number) = text.parse::<f64>() {
        return Some(units(number));
    }
    DateTime::parse_from_rfc3339(&text.replace(' ', "T"))
        .ok()
        .map(|time| time.timestamp_millis())
}

fn units(number: f64) -> i64 {
    if number.abs() >= 100_000_000_000.0 {
        number as i64
    } else {
        (number * 1000.0) as i64
    }
}

fn db_time(row: &Row<'_>, index: usize) -> Option<i64> {
    match row.get_ref(index).ok()? {
        ValueRef::Integer(value) => Some(units(value as f64)),
        ValueRef::Real(value) => Some(units(value)),
        ValueRef::Text(bytes) => {
            let text = std::str::from_utf8(bytes).ok()?;
            message_time(&Value::String(text.to_string()))
        }
        _ => None,
    }
}

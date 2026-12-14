use super::model::{flatten, time, Session};
use super::{extra, read};
use crate::storage::files;
use anyhow::Result;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub(super) fn discover(
    roots: &[PathBuf],
    project: &str,
    content: bool,
    id_filter: Option<&str>,
    diagnostics: &mut Vec<Value>,
) -> Vec<Session> {
    let mut paths = Vec::new();
    for root in roots {
        if root.is_file() {
            paths.push(root.clone());
        } else if root.exists() {
            match files::walk(root, 8) {
                Ok(found) => paths.extend(found),
                Err(error) => {
                    diagnostics.push(json!({"source":"pi","path":root,"reason":error.to_string()}))
                }
            }
        }
    }
    paths.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "jsonl")
    });
    paths.sort();
    paths.dedup();
    let candidates = paths.len();
    let mut sessions = Vec::new();
    for path in paths {
        match parse(&path, project, content, id_filter) {
            Ok(Some(session)) => sessions.push(session),
            Ok(None) => {}
            Err(error) => diagnostics.push(json!({
                "source":"pi",
                "file":path,
                "reason":error.to_string()
            })),
        }
    }
    diagnostics.push(json!({
        "source":"pi",
        "available":roots.iter().any(|root| root.exists()),
        "candidate_files":candidates
    }));
    sessions
}

fn parse(
    path: &Path,
    project: &str,
    content: bool,
    id_filter: Option<&str>,
) -> Result<Option<Session>> {
    let mut reader = read::input(path)?;
    let mut line = String::new();
    let mut number = 0usize;
    let fallback = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "pi-session".into());
    let mut session = Session::new("pi", fallback, path.to_path_buf());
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
        let time = time(&value["timestamp"]).or_else(|| time(&value["message"]["timestamp"]));
        session.stamp(time);
        match value["type"].as_str().unwrap_or("") {
            "session" => {
                if let Some(id) = value["id"].as_str() {
                    session.id = id.into();
                }
                if let Some(cwd) = value["cwd"].as_str().filter(|cwd| !cwd.is_empty()) {
                    session.cwd = Some(cwd.into());
                }
                if id_filter.is_some_and(|id| id != session.id) {
                    return Ok(None);
                }
                if !content
                    && session
                        .cwd
                        .as_ref()
                        .is_some_and(|cwd| !files::within(cwd, project))
                {
                    return Ok(None);
                }
            }
            "session_info" => {
                if session.title.is_none() {
                    session.title = value["name"]
                        .as_str()
                        .filter(|name| !name.trim().is_empty())
                        .map(String::from);
                }
            }
            "message" => {
                let message = &value["message"];
                match message["role"].as_str().unwrap_or("") {
                    "user" => {
                        session.message("user", flatten(&message["content"]), time, number);
                    }
                    "assistant" => {
                        session.message("assistant", flatten(&message["content"]), time, number);
                        if let Some(blocks) = message["content"].as_array() {
                            for block in blocks {
                                if matches!(
                                    block["type"].as_str(),
                                    Some("toolCall" | "tool_call" | "tool-call")
                                ) {
                                    session.tool(
                                        block["name"].as_str().unwrap_or("unknown"),
                                        block.get("arguments").unwrap_or(&Value::Null),
                                        time,
                                        number,
                                    );
                                }
                            }
                        }
                    }
                    "toolResult" | "tool_result" | "tool" => {
                        let text = flatten(&message["content"]);
                        if !text.is_empty() {
                            session.message("tool", text, time, number);
                        }
                    }
                    "bashExecution" => {
                        let command = message["command"].as_str().unwrap_or("");
                        let output = message["output"].as_str().unwrap_or("");
                        session.message("tool", format!("$ {command}\n{output}"), time, number);
                    }
                    "custom" => {
                        if message["display"].as_bool() == Some(true) {
                            session.message("user", flatten(&message["content"]), time, number);
                        }
                    }
                    "branchSummary" | "compactionSummary" => {
                        if let Some(summary) = message["summary"].as_str() {
                            session.message("system", summary.into(), time, number);
                        }
                    }
                    _ => {}
                }
            }
            "compaction" | "branch_summary" => {
                if let Some(summary) = value["summary"].as_str() {
                    session.message("system", summary.into(), time, number);
                }
            }
            _ => {}
        }
    }
    session.original_lines = number;
    Ok(extra::accept(session, project, content, id_filter))
}

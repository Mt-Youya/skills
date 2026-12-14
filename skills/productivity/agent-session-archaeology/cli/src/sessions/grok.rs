use super::model::{flatten, time, Session};
use super::{extra, read};
use crate::storage::files;
use anyhow::Result;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn discover(
    roots: &[PathBuf],
    project: &str,
    content: bool,
    id_filter: Option<&str>,
    diagnostics: &mut Vec<Value>,
) -> Vec<Session> {
    let mut summaries = Vec::new();
    for root in roots {
        if root.is_file() {
            if root.file_name().is_some_and(|name| name == "summary.json") {
                summaries.push(root.clone());
            }
        } else if root.exists() {
            match files::walk(root, 4) {
                Ok(found) => summaries.extend(
                    found
                        .into_iter()
                        .filter(|path| path.file_name().is_some_and(|name| name == "summary.json")),
                ),
                Err(error) => diagnostics
                    .push(json!({"source":"grok-build","path":root,"reason":error.to_string()})),
            }
        }
    }
    summaries.sort();
    summaries.dedup();
    let candidates = summaries.len();
    let mut sessions = Vec::new();
    for summary_path in summaries {
        let summary: Value = match fs::read(&summary_path)
            .map_err(anyhow::Error::from)
            .and_then(|bytes| Ok(serde_json::from_slice(&bytes)?))
        {
            Ok(summary) => summary,
            Err(error) => {
                diagnostics.push(json!({
                    "source":"grok-build",
                    "path":summary_path,
                    "reason":error.to_string()
                }));
                continue;
            }
        };
        let dir = summary_path.parent().unwrap();
        let history = dir.join("chat_history.jsonl");
        if !history.is_file() {
            continue;
        }
        let cwd = summary["info"]["cwd"]
            .as_str()
            .filter(|cwd| !cwd.is_empty())
            .or_else(|| {
                summary["git_root_dir"]
                    .as_str()
                    .filter(|cwd| !cwd.is_empty())
            });
        if !content && !cwd.is_some_and(|cwd| files::within(cwd, project)) {
            continue;
        }
        let id = summary["info"]["id"]
            .as_str()
            .or_else(|| summary["agent_id"].as_str())
            .or_else(|| dir.file_name().and_then(|name| name.to_str()))
            .unwrap_or("unknown");
        if id_filter.is_some_and(|wanted| wanted != id) {
            continue;
        }
        match parse(&history, &summary, id, cwd, project, content) {
            Ok(Some(session)) => sessions.push(session),
            Ok(None) => {}
            Err(error) => diagnostics.push(json!({
                "source":"grok-build",
                "file":history,
                "reason":error.to_string()
            })),
        }
    }
    diagnostics.push(json!({
        "source":"grok-build",
        "available":roots.iter().any(|root| root.exists()),
        "candidate_files":candidates
    }));
    sessions
}

fn parse(
    history: &Path,
    summary: &Value,
    id: &str,
    cwd: Option<&str>,
    project: &str,
    content: bool,
) -> Result<Option<Session>> {
    let mut session = Session::new("grok-build", id.into(), history.to_path_buf());
    session.cwd = cwd.map(String::from);
    session.title = summary["generated_title"]
        .as_str()
        .filter(|title| !title.trim().is_empty())
        .or_else(|| {
            summary["session_summary"]
                .as_str()
                .filter(|title| !title.trim().is_empty())
        })
        .map(String::from);
    session.stamp(time(&summary["created_at"]));
    session.stamp(time(&summary["updated_at"]));
    let mut reader = read::input(history)?;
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
        match value["type"].as_str().unwrap_or("") {
            "user" => {
                if !is_human_user(&value) {
                    continue;
                }
                let text = flatten(&value["content"]);
                session.message("user", user_query(&text), None, number);
            }
            "assistant" => {
                session.message("assistant", flatten(&value["content"]), None, number);
                if let Some(calls) = value["tool_calls"].as_array() {
                    for call in calls {
                        let input = call
                            .get("arguments")
                            .map(parse_arguments)
                            .unwrap_or(Value::Null);
                        session.tool(
                            call["name"].as_str().unwrap_or("unknown"),
                            &input,
                            None,
                            number,
                        );
                    }
                }
            }
            "tool_result" => {
                let text = flatten(&value["content"]);
                if !text.is_empty() {
                    session.message("tool", text, None, number);
                }
            }
            "backend_tool_call" => {
                let kind = &value["kind"];
                session.tool(
                    kind["tool_type"].as_str().unwrap_or("backend_tool_call"),
                    kind,
                    None,
                    number,
                );
            }
            _ => {}
        }
    }
    session.original_lines = number;
    Ok(extra::accept(session, project, content, Some(id)))
}

fn is_human_user(value: &Value) -> bool {
    let synthetic = value
        .get("synthetic_reason")
        .is_some_and(|reason| !reason.is_null() && reason.as_str() != Some(""));
    if synthetic {
        return false;
    }
    value
        .get("prompt_index")
        .is_some_and(|prompt| !prompt.is_null())
        || value["content"].to_string().contains("<user_query>")
}

fn user_query(text: &str) -> String {
    const START: &str = "<user_query>";
    const END: &str = "</user_query>";
    if let Some(start) = text.find(START) {
        let rest = &text[start + START.len()..];
        if let Some(end) = rest.find(END) {
            return rest[..end].trim().to_string();
        }
    }
    text.to_string()
}

fn parse_arguments(value: &Value) -> Value {
    value
        .as_str()
        .and_then(|text| serde_json::from_str(text).ok())
        .unwrap_or_else(|| value.clone())
}

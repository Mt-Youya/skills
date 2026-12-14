use super::model::{flatten, time, Session};
use super::read;
use anyhow::{Context, Result};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};

const OMITTED_PREFIX: &str = "[Tool result omitted";

pub(super) fn is_omitted_result(value: &Value) -> bool {
    value["type"] == "tool_result"
        && value["content"]
            .as_str()
            .is_some_and(|text| text.starts_with(OMITTED_PREFIX))
}

pub(super) fn session_id(summary: &Value, dir: &Path) -> String {
    summary["info"]["id"]
        .as_str()
        .or_else(|| summary["agent_id"].as_str())
        .filter(|id| !id.is_empty())
        .map(String::from)
        .or_else(|| {
            dir.file_name()
                .and_then(|name| name.to_str())
                .map(String::from)
        })
        .unwrap_or_else(|| "unknown".into())
}

pub(super) fn metadata(session: &mut Session, file: &Path) -> Result<()> {
    let dir = file
        .parent()
        .context("MAgent session file has no directory")?;
    let summary_path = dir.join("summary.json");
    let summary: Value = match fs::read(&summary_path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .with_context(|| format!("cannot parse {}", summary_path.display()))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error).with_context(|| format!("cannot read {}", summary_path.display()))
        }
    };
    session.id = session_id(&summary, dir);
    if session.title.is_none() {
        session.title = summary["generated_title"]
            .as_str()
            .filter(|title| !title.trim().is_empty())
            .or_else(|| {
                summary["session_summary"]
                    .as_str()
                    .filter(|title| !title.trim().is_empty())
            })
            .map(String::from);
    }
    if session.cwd.is_none() {
        session.cwd = summary["info"]["cwd"]
            .as_str()
            .filter(|cwd| !cwd.is_empty())
            .or_else(|| {
                summary["git_root_dir"]
                    .as_str()
                    .filter(|cwd| !cwd.is_empty())
            })
            .map(String::from);
    }
    session.stamp(time(&summary["created_at"]));
    session.stamp(time(&summary["updated_at"]));
    Ok(())
}

pub(super) fn row(session: &mut Session, value: &Value, line: usize) {
    match value["type"].as_str().unwrap_or("") {
        "user" => session.message("user", flatten(&value["content"]), None, line),
        "assistant" => {
            let text = value["content"]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| flatten(&value["content"]));
            session.message("assistant", text, None, line);
            if let Some(calls) = value["tool_calls"].as_array() {
                for call in calls {
                    let arguments = call
                        .get("arguments")
                        .map(parse_arguments)
                        .unwrap_or(Value::Null);
                    session.tool(
                        call["name"].as_str().unwrap_or("unknown"),
                        &arguments,
                        None,
                        line,
                    );
                }
            }
        }
        "tool_result" => {
            let content = &value["content"];
            let text = content
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| flatten(content));
            session.message("tool", text, None, line);
        }
        _ => {}
    }
}

fn parse_arguments(value: &Value) -> Value {
    value
        .as_str()
        .and_then(|text| serde_json::from_str(text).ok())
        .unwrap_or_else(|| value.clone())
}

pub(super) fn recover(
    session: &mut Session,
    file: &Path,
    omitted: &[(usize, String)],
) -> Result<usize> {
    if omitted.is_empty() {
        return Ok(0);
    }
    let Some(dir) = file.parent() else {
        return Ok(0);
    };
    let updates = dir.join("updates.jsonl");
    if !updates.is_file() {
        return Ok(0);
    }
    let wanted: HashSet<&str> = omitted.iter().map(|(_, id)| id.as_str()).collect();
    let mut texts = HashMap::<String, String>::new();
    let mut reader = read::input(&updates)?;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let update = &value["params"]["update"];
        if update["sessionUpdate"] != "tool_call_update" {
            continue;
        }
        let Some(id) = update["toolCallId"].as_str() else {
            continue;
        };
        if !wanted.contains(id) {
            continue;
        }
        if let Some(text) = result_text(update) {
            texts.insert(id.to_string(), text);
        }
    }
    let mut recovered = 0;
    for (line, id) in omitted {
        let Some(text) = texts.get(id) else {
            continue;
        };
        if let Some(message) = session.messages.iter_mut().find(|message| {
            message.line == *line
                && message.role == "tool"
                && message.text.starts_with(OMITTED_PREFIX)
        }) {
            message.text = text.clone();
            recovered += 1;
        }
    }
    Ok(recovered)
}

fn result_text(update: &Value) -> Option<String> {
    if let Some(blocks) = update["content"].as_array() {
        let text = blocks
            .iter()
            .filter_map(content_block_text)
            .collect::<Vec<_>>()
            .join("\n");
        if !text.trim().is_empty() {
            return Some(text);
        }
    }
    if let Some(text) = update["content"]
        .as_str()
        .filter(|text| !text.trim().is_empty())
    {
        return Some(text.into());
    }
    raw_text(&update["rawOutput"])
}

fn content_block_text(block: &Value) -> Option<String> {
    match block["type"].as_str().unwrap_or("") {
        "content" => {
            let inner = &block["content"];
            if inner["type"] == "text" {
                inner["text"].as_str().map(String::from)
            } else {
                None
            }
        }
        "text" => block["text"].as_str().map(String::from),
        _ => None,
    }
}

fn raw_text(raw: &Value) -> Option<String> {
    for value in [
        &raw["EditsApplied"]["tool_output_for_prompt"],
        &raw["TodosUpdated"]["summary_for_prompt"],
        &raw["Content"]["content"],
        &raw["Result"]["output"],
    ] {
        if let Some(text) = value.as_str().filter(|text| !text.is_empty()) {
            return Some(text.into());
        }
    }
    if let Some(results) = raw["MultiResult"]["results"].as_array() {
        let text = results
            .iter()
            .filter_map(|result| result["output"].as_str())
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n");
        if !text.is_empty() {
            return Some(text);
        }
    }
    for key in ["output", "text", "content"] {
        if let Some(text) = raw[key].as_str().filter(|text| !text.is_empty()) {
            return Some(text.into());
        }
    }
    None
}

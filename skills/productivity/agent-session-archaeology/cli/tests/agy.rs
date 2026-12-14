use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Fixture {
    root: tempfile::TempDir,
    home: PathBuf,
    project: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("stores");
        let project = root.path().join("project");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&project).unwrap();
        Self {
            root,
            home,
            project,
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_search"))
            .current_dir(&self.project)
            .env("SESSION_ARCHAEOLOGY_HOME", &self.home)
            .arg("--json")
            .args(args)
            .output()
            .unwrap()
    }

    fn scan(&self) -> Value {
        let result = self.run(&["sessions", "scan"]);
        let report = serde_json::from_slice::<Value>(&result.stdout).unwrap();
        assert!(report["data"].is_object(), "{report}");
        assert_eq!(
            result.status.success(),
            report["data"]["incomplete"] != true
        );
        report["data"].clone()
    }

    fn transcript(&self, id: &str, name: &str, rows: &[Value]) -> PathBuf {
        let path = self.home.join(format!(
            ".gemini/antigravity-cli/brain/{id}/.system_generated/logs/{name}"
        ));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = rows
            .iter()
            .map(|row| row.to_string())
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        fs::write(&path, text).unwrap();
        path
    }

    fn summary(&self, id: &str, title: &str, preview: &str, workspaces: &[String]) {
        let path = self
            .home
            .join(".gemini/antigravity-cli/conversation_summaries.db");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS conversation_summaries (
                    conversation_id TEXT PRIMARY KEY,
                    title TEXT NOT NULL DEFAULT '',
                    preview TEXT NOT NULL DEFAULT '',
                    workspace_uris TEXT NOT NULL DEFAULT '[]'
                )",
            )
            .unwrap();
        let uris = serde_json::to_string(workspaces).unwrap();
        connection
            .execute(
                "INSERT OR REPLACE INTO conversation_summaries
                 (conversation_id, title, preview, workspace_uris)
                 VALUES (?1, ?2, ?3, ?4)",
                params![id, title, preview, uris],
            )
            .unwrap();
    }

    fn file(&self, path: &str, text: &str) -> PathBuf {
        let file = self.home.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, text).unwrap();
        file
    }

    fn workspace_uris(&self, path: &Path) -> Vec<String> {
        vec![format!("file://{}", path.display())]
    }
}

fn user_input(step: usize, created_at: &str, text: &str) -> Value {
    json!({
        "step_index": step,
        "source": "USER_EXPLICIT",
        "type": "USER_INPUT",
        "status": "DONE",
        "created_at": created_at,
        "content": format!(
            "<USER_REQUEST>\n{text}\n</USER_REQUEST>\n<ADDITIONAL_METADATA>\nThe current local time is: 2026-10-22T01:00:00+08:00.\n</ADDITIONAL_METADATA>"
        )
    })
}

#[test]
fn agy_transcript_uses_summary_ownership_and_parses_tool_steps() {
    let f = Fixture::new();
    let id = "agy-one";
    let workspaces = f.workspace_uris(&f.project);
    f.summary(id, "Agy diagnostic", "find failure", &workspaces);
    let external = f.root.path().join("external");
    let external_workspaces = f.workspace_uris(&external);
    f.summary("agy-external", "External", "external", &external_workspaces);
    f.transcript(
        "agy-external",
        "transcript_full.jsonl",
        &[user_input(0, "2026-10-22T01:00:00Z", "external prompt")],
    );
    let transcript = f.transcript(
        id,
        "transcript_full.jsonl",
        &[
            user_input(0, "2026-10-22T01:00:00Z", "find failure"),
            json!({
                "step_index": 1,
                "source": "MODEL",
                "type": "PLANNER_RESPONSE",
                "status": "DONE",
                "created_at": "2026-10-22T01:01:00Z",
                "content": "checking",
                "tool_calls": [
                    {"name": "run_command", "args": {"CommandLine": "pwd", "Cwd": f.project}}
                ]
            }),
            json!({
                "step_index": 2,
                "source": "MODEL",
                "type": "RUN_COMMAND",
                "status": "DONE",
                "created_at": "2026-10-22T01:02:00Z",
                "content": "The command completed successfully.\nOutput:\n/src"
            }),
            json!({
                "step_index": 4,
                "source": "MODEL",
                "type": "PLANNER_RESPONSE",
                "status": "DONE",
                "created_at": "2026-10-22T01:03:00Z",
                "content": "done"
            }),
        ],
    );

    let data = f.scan();
    let rows = data["sessions"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["source"], "agy");
    assert_eq!(rows[0]["id"], id);
    assert_eq!(rows[0]["title"], "Agy diagnostic");
    assert_eq!(rows[0]["match"], "cwd");
    assert_eq!(rows[0]["messages"], 5);
    assert_eq!(rows[0]["userMessages"], 1);
    assert_eq!(rows[0]["original_lines"], 4);
    assert!(rows[0]["startedAt"].is_number());
    assert_eq!(
        rows[0]["file"],
        fs::canonicalize(&transcript)
            .unwrap()
            .to_string_lossy()
            .as_ref()
    );

    assert!(f
        .run(&["sessions", "resolve", "--source", "agy", "--id", id])
        .status
        .success());
    let exported = f.run(&["sessions", "export", "--full"]);
    assert!(exported.status.success());
    let text = fs::read_to_string(f.project.join(".agent-sessions/agy--agy-one.md")).unwrap();
    assert!(text.contains("find failure"));
    assert!(text.contains("checking"));
    assert!(text.contains("Tool: run_command"));
    assert!(text.contains("\"CommandLine\":\"pwd\""));
    assert!(text.contains("The command completed successfully."));
    assert!(text.contains("done"));
    assert!(text.contains("Original line 4"));
    assert!(!text.contains("ADDITIONAL_METADATA"));

    let doctor: Value = serde_json::from_slice(&f.run(&["doctor"]).stdout).unwrap();
    assert!(doctor["data"]["sources"]
        .as_array()
        .unwrap()
        .iter()
        .any(|source| source["source"] == "agy" && source["available"] == true));
}

#[test]
fn agy_cache_and_plain_transcript_are_fallbacks() {
    let f = Fixture::new();
    let id = "agy-cache";
    let workspaces = f.workspace_uris(&f.project);
    f.file(
        ".gemini/antigravity-cli/cache/conversation_metadata.json",
        &json!({
            "conversations": {
                id: {"summary": {
                    "Title": "",
                    "Preview": "cached prompt",
                    "WorkspaceURIs": workspaces
                }}
            }
        })
        .to_string(),
    );
    let transcript = f.transcript(
        id,
        "transcript.jsonl",
        &[
            user_input(0, "2026-10-22T01:00:00Z", "cached prompt"),
            json!({
                "step_index": 1,
                "source": "MODEL",
                "type": "PLANNER_RESPONSE",
                "status": "DONE",
                "created_at": "2026-10-22T01:01:00Z",
                "content": "cached reply"
            }),
        ],
    );
    let data = f.scan();
    assert_eq!(data["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(data["sessions"][0]["source"], "agy");
    assert_eq!(data["sessions"][0]["title"], "cached prompt");
    assert_eq!(data["sessions"][0]["messages"], 2);
    assert_eq!(
        data["sessions"][0]["file"],
        fs::canonicalize(&transcript)
            .unwrap()
            .to_string_lossy()
            .as_ref()
    );
}

#[test]
fn agy_history_fallback_and_content_search_are_explicit() {
    let f = Fixture::new();
    let id = "agy-history";
    f.transcript(
        id,
        "transcript_full.jsonl",
        &[
            user_input(0, "2026-10-22T01:00:00Z", "history-owned prompt"),
            json!({
                "step_index": 1,
                "source": "MODEL",
                "type": "PLANNER_RESPONSE",
                "status": "DONE",
                "created_at": "2026-10-22T01:01:00Z",
                "content": "history reply"
            }),
        ],
    );
    f.file(
        ".gemini/antigravity-cli/history.jsonl",
        &format!(
            "{}\n",
            json!({"conversationId": id, "workspace": f.project, "display": "hello"})
        ),
    );
    let orphan_prompt = format!("please inspect {}", f.project.display());
    f.transcript(
        "agy-orphan",
        "transcript_full.jsonl",
        &[user_input(0, "2026-10-22T01:00:00Z", &orphan_prompt)],
    );

    let data = f.scan();
    let rows = data["sessions"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], id);
    assert_eq!(rows[0]["match"], "cwd");

    let result = f.run(&["sessions", "scan", "--content"]);
    assert!(result.status.success());
    let data: Value = serde_json::from_slice(&result.stdout).unwrap();
    let rows = data["data"]["sessions"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows
        .iter()
        .any(|row| row["id"] == "agy-orphan" && row["match"] == "content"));
}

#[test]
fn agy_summary_change_invalidates_cached_metadata() {
    let f = Fixture::new();
    let id = "agy-incremental";
    let workspaces = f.workspace_uris(&f.project);
    f.summary(id, "Old title", "old prompt", &workspaces);
    f.transcript(
        id,
        "transcript_full.jsonl",
        &[
            user_input(0, "2026-10-22T01:00:00Z", "old prompt"),
            json!({
                "step_index": 1,
                "source": "MODEL",
                "type": "PLANNER_RESPONSE",
                "status": "DONE",
                "created_at": "2026-10-22T01:01:00Z",
                "content": "reply"
            }),
        ],
    );
    let baseline = f.root.path().join("baseline.json");
    fs::write(&baseline, &f.run(&["sessions", "scan"]).stdout).unwrap();
    f.summary(id, "New title", "old prompt", &workspaces);
    let result = f.run(&["sessions", "scan", "--since", baseline.to_str().unwrap()]);
    assert!(result.status.success());
    let data: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data["data"]["sessions"][0]["title"], "New title");
    assert!(data["data"]["unchanged"].as_array().unwrap().is_empty());
}

#[test]
fn agy_reads_summary_database_with_an_active_wal() {
    let f = Fixture::new();
    let id = "agy-wal";
    let workspaces = f.workspace_uris(&f.project);
    f.summary(id, "WAL session", "wal prompt", &workspaces);
    f.transcript(
        id,
        "transcript_full.jsonl",
        &[
            user_input(0, "2026-10-22T01:00:00Z", "wal prompt"),
            json!({
                "step_index": 1,
                "source": "MODEL",
                "type": "PLANNER_RESPONSE",
                "status": "DONE",
                "created_at": "2026-10-22T01:01:00Z",
                "content": "wal reply"
            }),
        ],
    );
    let path = f
        .home
        .join(".gemini/antigravity-cli/conversation_summaries.db");
    let connection = Connection::open(&path).unwrap();
    connection
        .pragma_update(None, "journal_mode", "WAL")
        .unwrap();
    connection
        .execute(
            "UPDATE conversation_summaries SET title = 'WAL title' WHERE conversation_id = ?1",
            params![id],
        )
        .unwrap();
    assert!(path
        .with_file_name("conversation_summaries.db-wal")
        .is_file());
    let data = f.scan();
    assert_eq!(data["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(data["sessions"][0]["title"], "WAL title");
    assert_eq!(data["sessions"][0]["match"], "cwd");
    drop(connection);
}

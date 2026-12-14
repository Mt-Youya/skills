use md5::{Digest, Md5};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

struct Fixture {
    _root: tempfile::TempDir,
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
            _root: root,
            home,
            project,
        }
    }

    fn file(&self, path: &str, text: &str) -> PathBuf {
        let path = self.home.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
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
        let report: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(report["ok"], true, "{report}");
        report["data"].clone()
    }
}

fn jsonl(rows: &[Value]) -> String {
    rows.iter()
        .map(|row| row.to_string())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn md5_hex(text: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn row(result: &Value) -> &Value {
    assert_eq!(result["sessions"].as_array().unwrap().len(), 1, "{result}");
    &result["sessions"][0]
}

#[test]
fn pi_sessions_are_discovered_from_the_default_store() {
    let f = Fixture::new();
    let text = jsonl(&[
        json!({"type":"session","version":3,"id":"pi-id","timestamp":"2026-02-14T18:30:00.000Z","cwd":f.project}),
        json!({"type":"session_info","id":"i","parentId":null,"timestamp":"2026-02-14T18:30:01.000Z","name":"Pi title"}),
        json!({"type":"message","id":"u1","parentId":null,"timestamp":"2026-02-14T18:30:02.000Z","message":{"role":"user","content":"pi question","timestamp":1771093802000i64}}),
        json!({"type":"message","id":"a1","parentId":"u1","timestamp":"2026-02-14T18:30:03.000Z","message":{"role":"assistant","content":[{"type":"text","text":"pi answer"},{"type":"toolCall","id":"call1","name":"bash","arguments":{"command":"pwd"}}],"timestamp":1771093803000i64}}),
        json!({"type":"message","id":"r1","parentId":"a1","timestamp":"2026-02-14T18:30:04.000Z","message":{"role":"toolResult","toolCallId":"call1","toolName":"bash","content":[{"type":"text","text":"/tmp"}],"isError":false,"timestamp":1771093804000i64}}),
    ]);
    f.file(
        ".pi/agent/sessions/--encoded-project--/1771093800000_pi-id.jsonl",
        &text,
    );
    let data = f.scan();
    let row = row(&data);
    assert_eq!(row["source"], "pi");
    assert_eq!(row["id"], "pi-id");
    assert_eq!(row["title"], "Pi title");
    assert_eq!(row["match"], "cwd");
    assert_eq!(row["messages"], 4);
    assert_eq!(row["userMessages"], 1);
    let exported = f.run(&["sessions", "export", "--full"]);
    assert!(exported.status.success());
    let markdown = fs::read_to_string(f.project.join(".agent-sessions/pi--pi-id.md")).unwrap();
    assert!(markdown.contains("pi question"));
    assert!(markdown.contains("Tool: bash"));
    assert!(markdown.contains("pi answer"));
}

#[test]
fn grok_build_uses_human_turns_and_tool_calls() {
    let f = Fixture::new();
    let dir = ".grok/sessions/--project--/grok-id";
    f.file(
        &format!("{dir}/summary.json"),
        &json!({
            "info":{"id":"grok-id","cwd":f.project},
            "generated_title":"Grok title",
            "created_at":"2026-02-14T18:30:00Z",
            "updated_at":"2026-02-14T18:31:00Z"
        })
        .to_string(),
    );
    f.file(
        &format!("{dir}/chat_history.jsonl"),
        &jsonl(&[
            json!({"type":"system","content":"system prompt"}),
            json!({"type":"user","prompt_index":0,"content":[{"type":"text","text":"<user_query>\ngrok prompt\n</user_query>"}]}),
            json!({"type":"user","prompt_index":1,"synthetic_reason":"project_instructions","content":[{"type":"text","text":"injected context"}]}),
            json!({"type":"assistant","content":"grok reply","tool_calls":[{"id":"c1","name":"run_terminal_command","arguments":"{\"cmd\":\"pwd\"}"}]}),
            json!({"type":"tool_result","tool_call_id":"c1","content":"grok tool output"}),
            json!({"type":"assistant","content":"grok done"}),
        ]),
    );
    let data = f.scan();
    let row = row(&data);
    assert_eq!(row["source"], "grok-build");
    assert_eq!(row["id"], "grok-id");
    assert_eq!(row["title"], "Grok title");
    assert_eq!(row["messages"], 5);
    let exported = f.run(&["sessions", "export", "--full"]);
    assert!(exported.status.success());
    let markdown =
        fs::read_to_string(f.project.join(".agent-sessions/grok-build--grok-id.md")).unwrap();
    assert!(markdown.contains("grok prompt"));
    assert!(markdown.contains("grok reply"));
    assert!(markdown.contains("grok tool output"));
    assert!(markdown.contains("grok done"));
    assert!(!markdown.contains("injected context"));
    assert!(!markdown.contains("<user_query>"));
}

#[test]
fn hermes_reads_state_db_and_snapshot_surfaces() {
    let f = Fixture::new();
    let dir = f.home.join(".hermes");
    fs::create_dir_all(dir.join("sessions")).unwrap();
    let connection = Connection::open(dir.join("state.db")).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE sessions (
                id TEXT PRIMARY KEY, cwd TEXT, title TEXT,
                started_at REAL, ended_at REAL
            );
            CREATE TABLE messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT, role TEXT,
                content TEXT, tool_calls TEXT, tool_call_id TEXT,
                tool_name TEXT, timestamp REAL
            );",
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO sessions (id, cwd, title, started_at, ended_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                "hermes-db",
                f.project.to_string_lossy(),
                "Hermes title",
                1760000000.0f64,
                1760000010.0f64
            ],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO sessions (id, cwd, title, started_at, ended_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                "hermes-snap",
                f.project.to_string_lossy(),
                "Hermes snapshot",
                1760000020.0f64,
                1760000030.0f64
            ],
        )
        .unwrap();
    let calls = json!([{"id":"call1","type":"function","function":{"name":"terminal","arguments":"{\"command\":\"pwd\"}"}}]).to_string();
    for (role, content, calls, time) in [
        ("user", "hermes question", None, 1760000001.0f64),
        (
            "assistant",
            "hermes answer",
            Some(calls.as_str()),
            1760000002.0,
        ),
        ("tool", "hermes tool output", None, 1760000003.0),
        ("assistant", "hermes done", None, 1760000004.0),
    ] {
        connection
            .execute(
                "INSERT INTO messages (session_id, role, content, tool_calls, timestamp) VALUES (?1, ?2, ?3, ?4, ?5)",
                params!["hermes-db", role, content, calls, time],
            )
            .unwrap();
    }
    drop(connection);
    f.file(
        ".hermes/sessions/session_hermes-snap.json",
        &json!({
            "session_id":"hermes-snap",
            "session_start":"2026-02-14T18:30:20Z",
            "last_updated":"2026-02-14T18:30:30Z",
            "messages":[
                {"role":"user","content":"snapshot question","timestamp":1760000021.0},
                {"role":"assistant","content":"snapshot answer","timestamp":1760000022.0}
            ]
        })
        .to_string(),
    );
    let data = f.scan();
    assert_eq!(data["sessions"].as_array().unwrap().len(), 2, "{data}");
    let db = data["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "hermes-db")
        .unwrap();
    assert_eq!(db["source"], "hermes");
    assert_eq!(db["title"], "Hermes title");
    assert_eq!(db["messages"], 5);
    assert_eq!(db["match"], "cwd");
    let snap = data["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "hermes-snap")
        .unwrap();
    assert_eq!(snap["messages"], 2);
    assert_eq!(snap["match"], "cwd");
}

#[test]
fn cursor_sqlite_sessions_resolve_workspace_with_md5() {
    let f = Fixture::new();
    let project = f.project.to_string_lossy().into_owned();
    let hash = md5_hex(&project);
    let directory = f.home.join(format!(".cursor/chats/{hash}/cursor-id"));
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("store.db");
    let connection = Connection::open(&path).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE blobs (id TEXT PRIMARY KEY, data BLOB);
             CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT);",
        )
        .unwrap();
    let meta = json!({
        "agentId":"cursor-id","latestRootBlobId":"root","name":"Cursor title",
        "createdAt":1760000000000i64,"lastUsedModel":"claude-sonnet-4-6"
    });
    connection
        .execute(
            "INSERT INTO meta (key, value) VALUES ('0', ?1)",
            params![hex(meta.to_string().as_bytes())],
        )
        .unwrap();
    for (id, data) in [
        (
            "u1",
            json!({"role":"user","id":"u1","content":[{"type":"text","text":"<user_query>\ncursor question\n</user_query>"}]}).to_string(),
        ),
        (
            "a1",
            json!({"role":"assistant","id":"a1","content":[
                {"type":"text","text":"cursor answer"},
                {"type":"tool-call","toolName":"Read","toolCallId":"tc1","args":{"path":"/tmp"}}
            ]}).to_string(),
        ),
        (
            "t1",
            json!({"role":"tool","id":"t1","content":[{"type":"text","text":"cursor tool output"}]}).to_string(),
        ),
        ("p1", json!({"path":project}).to_string()),
    ] {
        connection
            .execute(
                "INSERT INTO blobs (id, data) VALUES (?1, ?2)",
                params![id, data.as_bytes()],
            )
            .unwrap();
    }
    drop(connection);
    let data = f.scan();
    let row = row(&data);
    assert_eq!(row["source"], "cursor");
    assert_eq!(row["id"], "cursor-id");
    assert_eq!(row["title"], "Cursor title");
    assert_eq!(row["messages"], 4);
    assert_eq!(row["match"], "cwd");
}

#[test]
fn cline_v4_messages_and_legacy_task_history_are_supported() {
    let f = Fixture::new();
    let id = "cline-v4";
    let directory = format!(".cline/data/sessions/{id}/{id}");
    f.file(
        &format!("{directory}.json"),
        &json!({
            "version":1,
            "session_id":id,
            "source":"cli",
            "started_at":"2026-02-14T18:30:00Z",
            "ended_at":"2026-02-14T18:31:00Z",
            "cwd":f.project.to_string_lossy(),
            "workspace_root":f.project.to_string_lossy(),
            "metadata":{"title":"Cline title"}
        })
        .to_string(),
    );
    f.file(
        &format!("{directory}.messages.json"),
        &json!({
            "version":1,
            "sessionId":id,
            "agent":"lead",
            "updated_at":"2026-02-14T18:31:00Z",
            "messages":[
                {"role":"user","content":[{"type":"text","text":"cline question"}],"ts":1760000001000i64},
                {"role":"assistant","content":[
                    {"type":"text","text":"cline answer"},
                    {"type":"tool_use","id":"tc1","name":"run_command","input":{"CommandLine":"pwd"}}
                ],"ts":1760000002000i64},
                {"role":"user","content":[{"type":"tool_result","tool_use_id":"tc1","name":"run_command","content":"cline tool output"}],"ts":1760000003000i64}
            ]
        })
        .to_string(),
    );

    let task_id = "cline-task";
    f.file(
        &format!(".cline/data/tasks/{task_id}/api_conversation_history.json"),
        &json!([
            {"role":"user","content":[{"type":"text","text":"legacy cline question"}],"ts":1760000004000i64},
            {"role":"assistant","content":[{"type":"text","text":"legacy cline answer"}],"ts":1760000005000i64}
        ])
        .to_string(),
    );
    f.file(
        ".cline/data/state/taskHistory.json",
        &json!([{
            "id":task_id,
            "task":"Legacy cline title",
            "ts":1760000005000i64,
            "cwdOnTaskInitialization":f.project.to_string_lossy()
        }])
        .to_string(),
    );

    let data = f.scan();
    assert_eq!(data["sessions"].as_array().unwrap().len(), 2, "{data}");
    let rows = data["sessions"].as_array().unwrap();
    let v4 = rows.iter().find(|row| row["id"] == id).unwrap();
    assert_eq!(v4["source"], "cline");
    assert_eq!(v4["title"], "Cline title");
    assert_eq!(v4["messages"], 4);
    assert_eq!(v4["match"], "cwd");
    let legacy = rows.iter().find(|row| row["id"] == task_id).unwrap();
    assert_eq!(legacy["title"], "Legacy cline title");
    assert_eq!(legacy["messages"], 2);
    let exported = f.run(&["sessions", "export", "--full"]);
    assert!(exported.status.success());
    let markdown =
        fs::read_to_string(f.project.join(".agent-sessions/cline--cline-v4.md")).unwrap();
    assert!(markdown.contains("cline question"));
    assert!(markdown.contains("cline tool output"));
    assert!(markdown.contains("Tool: run_command"));
}

#[test]
fn doctor_lists_the_additional_mainstream_sources() {
    let f = Fixture::new();
    let result = f.run(&["doctor"]);
    assert!(result.status.success());
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    let sources: Vec<_> = report["data"]["sources"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|source| source["source"].as_str())
        .collect();
    for source in ["cursor", "grok-build", "pi", "hermes", "cline"] {
        assert!(sources.contains(&source), "{report}");
    }
    let unsupported: Vec<_> = report["data"]["unsupported"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|source| source["source"].as_str())
        .collect();
    for source in ["cursor", "grok-build", "pi", "hermes", "cline"] {
        assert!(!unsupported.contains(&source), "{report}");
    }
}

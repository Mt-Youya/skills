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

    fn file(&self, path: &Path, text: &str) -> PathBuf {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        path.to_path_buf()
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

    fn run_with_store(&self, args: &[&str], store: &str) -> Output {
        let mut all = args.to_vec();
        all.extend(["--store", store]);
        self.run(&all)
    }

    fn scan_with(&self, store: &str) -> Value {
        let result = self.run_with_store(&["sessions", "scan"], store);
        let report: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert!(result.status.success(), "{report}");
        report["data"].clone()
    }
}

fn claude_rows(project: &Path) -> String {
    format!(
        "{}\n{}\n",
        json!({"cwd": project, "type":"user", "message":{"content":[{"type":"text","text":"custom claude user"}]}}),
        json!({"cwd": project, "type":"assistant", "message":{"content":[{"type":"text","text":"custom claude reply"}]}})
    )
}

#[test]
fn store_option_adds_custom_roots_for_every_builtin_adapter() {
    let f = Fixture::new();
    let roots = f.root.path().join("external-stores");

    let claude = roots.join("claude");
    f.file(
        &claude.join("claude-custom.jsonl"),
        &claude_rows(&f.project),
    );
    let store = format!("claude-code={}", claude.display());
    let data = f.scan_with(&store);
    assert_eq!(data["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(data["sessions"][0]["source"], "claude-code");
    assert_eq!(data["sessions"][0]["id"], "claude-custom");
    assert_eq!(data["sessions"][0]["messages"], 2);
    assert!(f
        .run_with_store(
            &[
                "sessions",
                "resolve",
                "--source",
                "claude-code",
                "--id",
                "claude-custom"
            ],
            &store
        )
        .status
        .success());
    let exported = f.run_with_store(&["sessions", "export", "--full"], &store);
    assert!(exported.status.success());
    assert!(fs::read_to_string(
        f.project
            .join(".agent-sessions/claude-code--claude-custom.md")
    )
    .unwrap()
    .contains("custom claude reply"));

    let codex = roots.join("codex");
    f.file(
        &codex.join("codex-custom.jsonl"),
        &format!(
            "{}\n{}\n",
            json!({"type":"session_meta","payload":{"id":"codex-custom","cwd":f.project,"timestamp":"2026-10-22T01:00:00Z"}}),
            json!({"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"custom codex user"}]}})
        ),
    );
    let data = f.scan_with(&format!("codex={}", codex.display()));
    assert_eq!(data["sessions"][0]["source"], "codex");
    assert_eq!(data["sessions"][0]["id"], "codex-custom");
    assert_eq!(data["sessions"][0]["messages"], 1);

    let dsh = roots.join("dsh");
    let body = format!(
        "{}\n{}\n",
        json!({"type":"session","id":"dsh-custom","cwd":f.project,"createdAt":"2026-10-22T01:00:00Z"}),
        json!({"type":"user/message","data":{"content":"custom dsh user"}})
    );
    f.file(&dsh.join("session-dsh-custom/session.v1.jsonl.zstd"), "");
    fs::write(
        dsh.join("session-dsh-custom/session.v1.jsonl.zstd"),
        zstd::stream::encode_all(body.as_bytes(), 1).unwrap(),
    )
    .unwrap();
    let data = f.scan_with(&format!("dsh={}", dsh.display()));
    assert_eq!(data["sessions"][0]["source"], "dsh");
    assert_eq!(data["sessions"][0]["id"], "dsh-custom");

    let magent = roots.join("magent");
    let magent_dir = magent.join("slug").join("magent-custom");
    f.file(
        &magent_dir.join("summary.json"),
        &json!({"info":{"id":"magent-custom","cwd":f.project},"generated_title":"Custom MAgent"})
            .to_string(),
    );
    f.file(
        &magent_dir.join("chat_history.jsonl"),
        &format!(
            "{}\n",
            json!({"type":"user","content":[{"type":"text","text":"custom magent user"}]})
        ),
    );
    let data = f.scan_with(&format!("magent={}", magent.display()));
    assert_eq!(data["sessions"][0]["source"], "magent");
    assert_eq!(data["sessions"][0]["id"], "magent-custom");
    assert_eq!(data["sessions"][0]["title"], "Custom MAgent");

    let agy = roots.join("agy-root");
    let id = "agy-custom";
    f.file(
        &agy.join(format!(
            "brain/{id}/.system_generated/logs/transcript_full.jsonl"
        )),
        &format!(
            "{}\n{}\n",
            json!({
                "step_index": 0,
                "source": "USER_EXPLICIT",
                "type": "USER_INPUT",
                "status": "DONE",
                "created_at": "2026-10-22T01:00:00Z",
                "content": "<USER_REQUEST>\ncustom agy user\n</USER_REQUEST>"
            }),
            json!({
                "step_index": 1,
                "source": "MODEL",
                "type": "PLANNER_RESPONSE",
                "status": "DONE",
                "created_at": "2026-10-22T01:01:00Z",
                "content": "custom agy reply"
            })
        ),
    );
    f.file(
        &agy.join("cache/conversation_metadata.json"),
        &json!({
            "conversations": {
                id: {"summary": {
                    "Title": "Custom agy",
                    "Preview": "custom agy user",
                    "WorkspaceURIs": [format!("file://{}", f.project.display())]
                }}
            }
        })
        .to_string(),
    );
    let data = f.scan_with(&format!("agy={}", agy.join("brain").display()));
    assert_eq!(data["sessions"][0]["source"], "agy");
    assert_eq!(data["sessions"][0]["id"], id);
    assert_eq!(data["sessions"][0]["title"], "Custom agy");

    let copilot = roots.join("copilot");
    let hash = copilot.join("hash");
    f.file(
        &hash.join("workspace.json"),
        &json!({"folder":format!("file://{}", f.project.display())}).to_string(),
    );
    f.file(
        &hash.join("chatSessions/chat.jsonl"),
        &format!(
            "{}\n{}\n",
            json!({"kind":0,"v":{"requests":[]}}),
            json!({"kind":1,"k":["requests",0],"v":{"message":{"text":"custom copilot user"},"response":[{"value":"custom copilot reply"}]}})
        ),
    );
    let data = f.scan_with(&format!("copilot={}", copilot.display()));
    assert_eq!(data["sessions"][0]["source"], "copilot");
    assert_eq!(data["sessions"][0]["messages"], 2);
}

#[test]
fn store_paths_expand_tilde_relative_to_the_session_home() {
    let f = Fixture::new();
    let claude = f.home.join("relocated-claude");
    f.file(&claude.join("session.jsonl"), &claude_rows(&f.project));
    let data = f.scan_with("claude=~/relocated-claude");
    assert_eq!(data["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(data["sessions"][0]["source"], "claude-code");
}

#[test]
fn store_arguments_require_a_known_source_and_existing_path() {
    let f = Fixture::new();
    let missing = f.root.path().join("does-not-exist");
    let cases = [
        ("claude-code".to_string(), "SOURCE=PATH"),
        (
            format!("not-a-source={}", f.project.display()),
            "unknown --store source",
        ),
        (
            format!("claude-code={}", missing.display()),
            "does not exist",
        ),
    ];
    for (spec, expected) in cases {
        let result = f.run(&["sessions", "scan", "--store", &spec]);
        assert!(!result.status.success());
        let error: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(error["ok"], false);
        assert!(
            error["error"]["message"]
                .as_str()
                .unwrap_or("")
                .contains(expected),
            "{error}"
        );
    }
}

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_repo-audit"))
}

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, content).expect("write file");
}

fn build_fixture() -> TempDir {
    let dir = TempDir::new().expect("create tempdir");
    let root = dir.path();

    // Workspace manifests
    write_file(
        &root.join("crates/kernel/Cargo.toml"),
        "[package]\nname=\"kernel\"\n",
    );
    write_file(
        &root.join("crates/api/Cargo.toml"),
        "[package]\nname=\"api\"\n",
    );
    write_file(&root.join("apps/web/package.json"), "{\"name\":\"web\"}\n");
    write_file(
        &root.join("apps/admin/package.json"),
        "{\"name\":\"admin\"}\n",
    );

    // 1. module-pairs + 2. prefix-repeat (Rust)
    write_file(
        &root.join("crates/kernel/src/error.rs"),
        "pub enum Err {}\n#[cfg(test)]\nmod error_tests;\n",
    );
    write_file(
        &root.join("crates/kernel/src/error/error_tests.rs"),
        "#[test]\nfn ok() {}\n",
    );

    // 2. prefix-repeat (TS singular)
    write_file(
        &root.join("apps/web/src/pages/skills/skill-dialog.tsx"),
        "export function Dialog() { return null }\n",
    );

    // 3. thin-wrappers
    write_file(
        &root.join("crates/api/src/router.rs"),
        "pub use crate::http::router;\n",
    );

    // 4. cross-dup (identical + same-role + tiny adapter filtered out)
    let shared: String = (0..20)
        .map(|i| format!("export const line{i} = {i}\n"))
        .collect();
    write_file(&root.join("apps/web/src/lib/dates.ts"), &shared);
    write_file(&root.join("apps/admin/src/lib/dates.ts"), &shared);
    let http_a: String = (0..18)
        .map(|i| format!("export const a{i} = {i}\n"))
        .collect();
    let http_b: String = (0..18)
        .map(|i| format!("export const b{i} = {i}\n"))
        .collect();
    write_file(&root.join("apps/web/src/lib/http.ts"), &http_a);
    write_file(&root.join("apps/admin/src/lib/http.ts"), &http_b);
    write_file(
        &root.join("apps/web/src/lib/tiny.ts"),
        "export { x } from 'shared'\n",
    );
    write_file(
        &root.join("apps/admin/src/lib/tiny.ts"),
        "export { x } from 'shared'\n",
    );

    // 5. prefix-clusters
    for name in [
        "run-events.ts",
        "run-panel.tsx",
        "run-toolbar.tsx",
        "comments.tsx",
        "header.tsx",
    ] {
        write_file(
            &root.join("apps/web/src/pages/issues").join(name),
            "export const x = 1\n",
        );
    }

    // 6. line-limit (55 lines; generated file 80 lines ignored)
    let huge: String = (0..55)
        .map(|i| format!("const X_{i}: i32 = {i};\n"))
        .collect();
    write_file(&root.join("crates/api/src/huge.rs"), &huge);
    let gen_file: String = (0..80).map(|i| format!("// gen {i}\n")).collect();
    write_file(&root.join("apps/web/src/routeTree.gen.ts"), &gen_file);

    // 7. symlinks (degraded text file + broken unix symlink)
    write_file(&root.join("docs/rule.md"), "# Real Rule\n");
    write_file(&root.join(".claude/rules/rule.md"), "../../docs/rule.md\n");
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        "../../docs/missing.md",
        root.join(".claude/rules/broken.md"),
    )
    .expect("create broken symlink");

    // 8. non-leaf-impl + 9. rust-imports
    let bloated_mod = format!(
        "pub mod child;\n\nuse std::{{fs, path::Path}};\nuse crate::types::*;\n\npub struct Handler;\n{}\n",
        (0..24)
            .map(|i| format!("pub fn helper_{i}(p: &Path) -> bool {{ fs::metadata(p).is_ok() }}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    write_file(&root.join("crates/api/src/handlers/mod.rs"), &bloated_mod);
    write_file(
        &root.join("crates/api/src/handlers/child.rs"),
        "pub fn leaf() {}\n",
    );

    dir
}

#[test]
fn help_and_doctor_work_offline_without_auth() {
    let help = bin().arg("--help").output().expect("run --help");
    assert!(help.status.success(), "--help should exit 0");
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("doctor"), "help should list doctor");
    assert!(stdout.contains("workspaces"), "help should list workspaces");
    assert!(stdout.contains("scan"), "help should list scan");
    assert!(stdout.contains("inspect"), "help should list inspect");

    let tmp = build_fixture();
    let doc = bin()
        .args(["--json", "doctor", "--root"])
        .arg(tmp.path())
        .output()
        .expect("run doctor");
    assert!(doc.status.success(), "doctor should exit 0");
    let json: Value = serde_json::from_slice(&doc.stdout).expect("valid doctor json");
    assert_eq!(json["ok"], true);
    assert_eq!(json["data"]["mode"], "offline");
    assert_eq!(json["data"]["auth"]["required"], false);
    assert_eq!(json["data"]["workspace_units"], 4);
}

#[test]
fn workspaces_list_discovers_monorepo_units() {
    let tmp = build_fixture();
    let out = bin()
        .args(["--json", "workspaces", "list", "--root"])
        .arg(tmp.path())
        .output()
        .expect("run workspaces list");
    assert!(out.status.success(), "workspaces list should exit 0");
    let json: Value = serde_json::from_slice(&out.stdout).expect("valid workspaces json");
    assert_eq!(json["ok"], true);
    assert_eq!(json["data"]["count"], 4);
    let ids: Vec<&str> = json["data"]["units"]
        .as_array()
        .expect("units array")
        .iter()
        .filter_map(|u| u["id"].as_str())
        .collect();
    assert!(ids.contains(&"crates/kernel"));
    assert!(ids.contains(&"apps/web"));
}

#[test]
fn scan_detects_all_nine_categories_and_respects_config_file() {
    let tmp = build_fixture();
    write_file(&tmp.path().join(".repo-audit.toml"), "max_lines = 40\n");

    let out = bin()
        .args(["--json", "scan", "--root"])
        .arg(tmp.path())
        .output()
        .expect("run scan");
    assert!(out.status.success(), "scan should exit 0 without fail flag");
    let json: Value = serde_json::from_slice(&out.stdout).expect("valid scan json");
    assert_eq!(json["ok"], true);
    let checks = &json["data"]["checks"];

    assert_eq!(
        checks["module-pairs"]
            .as_array()
            .expect("module-pairs array")
            .len(),
        1
    );
    assert_eq!(
        checks["module-pairs"][0]["file"],
        "crates/kernel/src/error.rs"
    );

    let repeats: Vec<&str> = checks["prefix-repeat"]
        .as_array()
        .expect("prefix-repeat array")
        .iter()
        .filter_map(|i| i["path"].as_str())
        .collect();
    assert!(repeats.contains(&"crates/kernel/src/error/error_tests.rs"));
    assert!(repeats.contains(&"apps/web/src/pages/skills/skill-dialog.tsx"));

    let wrappers: Vec<&str> = checks["thin-wrappers"]
        .as_array()
        .expect("thin-wrappers array")
        .iter()
        .filter_map(|i| i["path"].as_str())
        .collect();
    assert!(wrappers.contains(&"crates/api/src/router.rs"));

    let dups = checks["cross-dup"].as_array().expect("cross-dup array");
    assert!(dups
        .iter()
        .any(|d| d["relative_path"] == "lib/dates.ts" && d["kind"] == "IDENTICAL"));
    assert!(dups
        .iter()
        .any(|d| d["relative_path"] == "lib/http.ts" && d["kind"] == "SAME_ROLE"));
    assert!(!dups.iter().any(|d| d["relative_path"] == "lib/tiny.ts"));

    assert_eq!(
        checks["prefix-clusters"]
            .as_array()
            .expect("prefix-clusters array")
            .len(),
        1
    );
    assert_eq!(checks["prefix-clusters"][0]["prefix"], "run");

    let lines = checks["line-limit"].as_array().expect("line-limit array");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["path"], "crates/api/src/huge.rs");

    let syms = checks["symlinks"].as_array().expect("symlinks array");
    assert!(syms
        .iter()
        .any(|s| s["path"] == ".claude/rules/rule.md" && s["kind"] == "degraded-symlink"));
    #[cfg(unix)]
    assert!(syms
        .iter()
        .any(|s| s["path"] == ".claude/rules/broken.md" && s["kind"] == "broken-symlink"));

    let non_leaf = checks["non-leaf-impl"]
        .as_array()
        .expect("non-leaf-impl array");
    assert_eq!(non_leaf.len(), 1);
    assert_eq!(non_leaf[0]["path"], "crates/api/src/handlers/mod.rs");

    let imports = checks["rust-imports"]
        .as_array()
        .expect("rust-imports array");
    assert!(imports
        .iter()
        .any(|i| i["kind"] == "nested-use-group" && i["path"] == "crates/api/src/handlers/mod.rs"));
    assert!(imports
        .iter()
        .any(|i| i["kind"] == "glob-import" && i["path"] == "crates/api/src/handlers/mod.rs"));
}

#[test]
fn check_fail_on_findings_returns_exit_1_with_data_envelope() {
    let tmp = build_fixture();
    let root = tmp.path().to_str().expect("utf-8 tempdir path");
    let out = bin()
        .args([
            "--json",
            "check",
            "line-limit",
            "--root",
            root,
            "--max-lines",
            "40",
            "--fail-on-findings",
        ])
        .output()
        .expect("run check");
    assert_eq!(out.status.code(), Some(1));
    let json: Value = serde_json::from_slice(&out.stdout).expect("valid check json");
    assert_eq!(json["ok"], false);
    assert_eq!(json["data"]["total_findings"], 1);
}

#[test]
fn resolve_inspect_and_diff_pair_compose_cleanly_and_block_traversal() {
    let tmp = build_fixture();
    let root = tmp.path().to_str().expect("utf-8 tempdir path");

    let res = bin()
        .args([
            "--json", "resolve", "error.rs", "--root", root, "--scope", "crates",
        ])
        .output()
        .expect("run resolve");
    assert!(res.status.success(), "resolve should exit 0");
    let rj: Value = serde_json::from_slice(&res.stdout).expect("valid resolve json");
    assert_eq!(rj["data"]["ambiguous"], false);
    assert_eq!(
        rj["data"]["matches"][0]["path"],
        "crates/kernel/src/error.rs"
    );
    assert_eq!(
        rj["data"]["matches"][0]["sibling_dir"],
        "crates/kernel/src/error/"
    );

    let ins = bin()
        .args([
            "--json",
            "inspect",
            "crates/api/src/huge.rs",
            "--root",
            root,
            "--from",
            "1",
            "--limit",
            "10",
        ])
        .output()
        .expect("run inspect");
    assert!(ins.status.success(), "inspect should exit 0");
    let ij: Value = serde_json::from_slice(&ins.stdout).expect("valid inspect json");
    assert_eq!(ij["data"]["total_lines"], 55);
    assert_eq!(
        ij["data"]["lines"].as_array().expect("lines array").len(),
        10
    );
    assert_eq!(ij["data"]["read_to_eof"], false);
    assert_eq!(ij["data"]["next_from"], 11);

    let escape = bin()
        .args(["--json", "inspect", "../../etc/passwd", "--root", root])
        .output()
        .expect("run escape inspect");
    assert_eq!(escape.status.code(), Some(1));
    let ej: Value = serde_json::from_slice(&escape.stdout).expect("valid escape error json");
    assert_eq!(ej["ok"], false);

    let dp = bin()
        .args([
            "--json",
            "diff-pair",
            "apps/web/src/lib/dates.ts",
            "apps/admin/src/lib/dates.ts",
            "--root",
            root,
        ])
        .output()
        .expect("run diff-pair");
    assert!(dp.status.success(), "diff-pair should exit 0");
    let dj: Value = serde_json::from_slice(&dp.stdout).expect("valid diff-pair json");
    assert_eq!(dj["data"]["identical"], true);
    assert_eq!(dj["data"]["line_jaccard_similarity"], 1.0);
}

#[cfg(unix)]
#[test]
fn fix_symlinks_supports_dry_run_and_restores_degraded_symlink() {
    let tmp = build_fixture();
    let root = tmp.path().to_str().expect("utf-8 tempdir path");
    let target_file = tmp.path().join(".claude/rules/rule.md");

    let dry = bin()
        .args(["--json", "fix", "symlinks", "--root", root, "--dry-run"])
        .output()
        .expect("run fix dry-run");
    assert!(dry.status.success(), "dry-run should exit 0");
    let dj: Value = serde_json::from_slice(&dry.stdout).expect("valid dry-run json");
    assert_eq!(dj["data"]["dry_run"], true);
    assert_eq!(dj["data"]["actions"][0]["status"], "would_restore_symlink");
    assert!(!target_file.is_symlink(), "dry-run must not mutate files");

    let live = bin()
        .args([
            "--json",
            "fix",
            "symlinks",
            "--root",
            root,
            "--path",
            ".claude/rules/rule.md",
        ])
        .output()
        .expect("run fix live");
    assert!(live.status.success(), "live fix should exit 0");
    let lj: Value = serde_json::from_slice(&live.stdout).expect("valid live fix json");
    assert_eq!(lj["data"]["actions"][0]["status"], "restored");
    assert!(
        target_file.is_symlink(),
        "degraded file should become symlink"
    );
    assert_eq!(
        fs::read_link(&target_file)
            .expect("read restored symlink")
            .to_str()
            .expect("utf-8 target"),
        "../../docs/rule.md"
    );
}

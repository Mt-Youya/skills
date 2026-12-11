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

#[test]
fn non_leaf_impl_flags_bloated_hubs_but_allows_leaf_tests_and_clean_hubs() {
    let dir = TempDir::new().expect("create tempdir");
    let root = dir.path();

    // Clean non-leaf hub: declarations + re-exports + cfg(test) block only.
    write_file(
        &root.join("src/clean/mod.rs"),
        r#"//! Pure structural module hub.

pub mod alpha;
pub mod beta;

pub use alpha::{
    Alpha,
    AlphaConfig,
};
pub use beta::Beta;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        let _ = 1 + 1;
        let _ = 2 + 2;
    }
}
"#,
    );
    write_file(
        &root.join("src/clean/alpha.rs"),
        "pub struct Alpha;\npub struct AlphaConfig;\n",
    );
    write_file(&root.join("src/clean/beta.rs"), "pub struct Beta;\n");

    // Leaf module with `mod tests;` (allowed by Google Rust Style Guide).
    let leaf_lines = (0..30)
        .map(|i| format!("pub fn leaf_fn_{i}() -> usize {{ {i} }}"))
        .collect::<Vec<_>>()
        .join("\n");
    write_file(
        &root.join("src/leaf/mod.rs"),
        &format!("{leaf_lines}\n#[cfg(test)]\nmod tests;\n"),
    );
    write_file(&root.join("src/leaf/tests.rs"), "#[test]\nfn t() {}\n");

    // Small glue in main.rs (below default 20 lines, flagged when threshold = 0).
    write_file(
        &root.join("src/main.rs"),
        "mod clean;\nfn main() {\n    let _ = 1;\n}\n",
    );

    // Bloated non-leaf module (exceeds default 20 impl lines).
    let bloated_fns = (0..22)
        .map(|i| format!("pub fn api_{i}() -> usize {{ {i} }}"))
        .collect::<Vec<_>>()
        .join("\n");
    write_file(
        &root.join("src/bloated/mod.rs"),
        &format!("pub mod worker;\npub struct Service;\n{bloated_fns}\n"),
    );
    write_file(&root.join("src/bloated/worker.rs"), "pub fn work() {}\n");

    let root_str = root.to_str().expect("utf-8 root");

    // Default threshold (20): flags only src/bloated/mod.rs.
    let out = bin()
        .args(["--json", "check", "non-leaf-impl", "--root", root_str])
        .output()
        .expect("run non-leaf-impl");
    assert!(
        out.status.success(),
        "check should exit 0 without fail flag"
    );
    let json: Value = serde_json::from_slice(&out.stdout).expect("valid json");
    let findings = json["data"]["checks"]["non-leaf-impl"]
        .as_array()
        .expect("non-leaf-impl array");
    assert_eq!(
        findings.len(),
        1,
        "only bloated/mod.rs should trigger default threshold"
    );
    assert_eq!(findings[0]["path"], "src/bloated/mod.rs");

    // Strict threshold (0): flags src/bloated/mod.rs and src/main.rs, still allows clean/mod.rs and leaf/mod.rs.
    let strict = bin()
        .args([
            "--json",
            "check",
            "non-leaf-impl",
            "--root",
            root_str,
            "--max-non-leaf-lines",
            "0",
        ])
        .output()
        .expect("run strict non-leaf-impl");
    assert!(
        strict.status.success(),
        "strict check should exit 0 without fail flag"
    );
    let strict_json: Value = serde_json::from_slice(&strict.stdout).expect("valid strict json");
    let paths: Vec<&str> = strict_json["data"]["checks"]["non-leaf-impl"]
        .as_array()
        .expect("strict array")
        .iter()
        .filter_map(|f| f["path"].as_str())
        .collect();
    assert!(paths.contains(&"src/bloated/mod.rs"));
    assert!(paths.contains(&"src/main.rs"));
    assert!(!paths.contains(&"src/clean/mod.rs"));
    assert!(!paths.contains(&"src/leaf/mod.rs"));
}

#[test]
fn rust_imports_enforces_module_granularity_and_glob_exceptions() {
    let dir = TempDir::new().expect("create tempdir");
    let root = dir.path();

    // Non-leaf hub using allowed `pub use leaf::*;` and clean module-granular imports.
    write_file(
        &root.join("src/hub/mod.rs"),
        r#"pub mod leaf;
pub use leaf::*;
use std::collections::{BTreeMap, BTreeSet};
"#,
    );

    // Leaf module mixing allowed exceptions with disallowed imports + strings/comments decoys.
    write_file(
        &root.join("src/hub/leaf.rs"),
        r#"use std::{
    fs,
    path::Path,
};
use crate::model::*;

pub enum Color {
    Red,
    Blue,
}

pub fn describe(c: Color) -> &'static str {
    use Color::*;
    let _decoy = "use foo::{a, b::c}; use bar::*;";
    /* use baz::*; */
    match c {
        Red => "red",
        Blue => "blue",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok() {
        assert_eq!(describe(Color::Red), "red");
    }
}
"#,
    );

    let root_str = root.to_str().expect("utf-8 root");
    let out = bin()
        .args(["--json", "check", "rust-imports", "--root", root_str])
        .output()
        .expect("run rust-imports");
    assert!(
        out.status.success(),
        "rust-imports should exit 0 without fail flag"
    );
    let json: Value = serde_json::from_slice(&out.stdout).expect("valid rust-imports json");
    let findings = json["data"]["checks"]["rust-imports"]
        .as_array()
        .expect("rust-imports array");

    assert_eq!(
        findings.len(),
        2,
        "expected exactly nested-use-group and glob-import in leaf.rs, got: {findings:?}"
    );
    assert!(findings
        .iter()
        .any(|f| f["path"] == "src/hub/leaf.rs" && f["kind"] == "nested-use-group"));
    assert!(findings
        .iter()
        .any(|f| f["path"] == "src/hub/leaf.rs" && f["kind"] == "glob-import"));
}

#[test]
fn self_dogfood_cli_crate_passes_all_nine_checks_cleanly() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let out = bin()
        .args([
            "--json",
            "scan",
            "--root",
            manifest_dir,
            "--checks",
            "all",
            "--max-non-leaf-lines",
            "0",
            "--fail-on-findings",
        ])
        .output()
        .expect("run self-dogfood scan");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "repo-audit crate should pass all 9 checks with 0 findings, output: {stdout}"
    );
    let json: Value = serde_json::from_slice(&out.stdout).expect("valid self-dogfood json");
    assert_eq!(json["ok"], true);
    assert_eq!(json["data"]["total_findings"], 0);
}

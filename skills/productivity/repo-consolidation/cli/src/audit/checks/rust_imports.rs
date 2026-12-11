//! Detects Google Rust Style Guide import violations (`nested-use-group` and `glob-import`).
//!
//! - `nested-use-group`: a `use` statement imports from multiple modules via `::` inside `{...}`
//!   (violating `imports_granularity = Module`).
//! - `glob-import`: a `use ...::*;` statement outside allowed exceptions (`use super::*`,
//!   non-leaf `pub use submodule::*`, and function-local `use Enum::*`).

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::audit::checks::syntax;
use crate::audit::types::RustImportFinding;
use crate::audit::walk;

#[must_use]
pub fn check_rust_imports(root: &Path, files: &[PathBuf]) -> Vec<RustImportFinding> {
    let mut findings = Vec::new();

    for file in files {
        if file.is_symlink() || walk::is_generated(file) {
            continue;
        }
        let is_rust = file
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"));
        if !is_rust {
            continue;
        }
        let Ok(source) = fs::read_to_string(file) else {
            continue;
        };
        let rel = walk::rel_posix(file, root);
        let lines = syntax::scan_rust_lines(&source);
        let is_non_leaf = !syntax::collect_non_test_submodules(&lines).is_empty();

        for stmt in collect_use_statements(&lines) {
            if has_nested_use_group(&stmt.tree) {
                findings.push(RustImportFinding {
                    path: rel.clone(),
                    line: stmt.start_line,
                    kind: "nested-use-group".to_string(),
                    statement: stmt.display.clone(),
                });
            }
            if has_disallowed_glob(&stmt, is_non_leaf) {
                findings.push(RustImportFinding {
                    path: rel.clone(),
                    line: stmt.start_line,
                    kind: "glob-import".to_string(),
                    statement: stmt.display,
                });
            }
        }
    }

    findings.sort_by(|a, b| a.path.cmp(&b.path).then_with(|| a.line.cmp(&b.line)));
    findings
}

struct UseStatement {
    start_line: usize,
    depth_at_start: usize,
    is_pub: bool,
    tree: String,
    display: String,
}

fn collect_use_statements(lines: &[syntax::CleanedLine]) -> Vec<UseStatement> {
    static RE_USE_START: OnceLock<Regex> = OnceLock::new();
    let re_use = RE_USE_START.get_or_init(|| {
        Regex::new(r"^(pub(?:\([^)]*\))?\s+)?use\s+(.+)$").expect("valid rust use statement regex")
    });

    let mut out = Vec::new();
    let mut active_start: Option<(usize, usize, bool, String)> = None;

    for line in lines {
        let trimmed = line.code.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some((start_line, depth, is_pub, mut buf)) = active_start.take() {
            buf.push(' ');
            buf.push_str(trimmed);
            if let Some(semi_idx) = buf.find(';') {
                let full = normalize_whitespace(&buf[..=semi_idx]);
                if let Some(tree) = extract_use_tree(&full) {
                    out.push(UseStatement {
                        start_line,
                        depth_at_start: depth,
                        is_pub,
                        tree,
                        display: full,
                    });
                }
            } else {
                active_start = Some((start_line, depth, is_pub, buf));
            }
            continue;
        }

        if let Some(caps) = re_use.captures(trimmed) {
            let is_pub = caps.get(1).is_some();
            if let Some(semi_idx) = trimmed.find(';') {
                let full = normalize_whitespace(&trimmed[..=semi_idx]);
                if let Some(tree) = extract_use_tree(&full) {
                    out.push(UseStatement {
                        start_line: line.line_number,
                        depth_at_start: line.depth_before,
                        is_pub,
                        tree,
                        display: full,
                    });
                }
            } else {
                active_start = Some((
                    line.line_number,
                    line.depth_before,
                    is_pub,
                    trimmed.to_string(),
                ));
            }
        }
    }

    out
}

fn normalize_whitespace(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_use_tree(full_stmt: &str) -> Option<String> {
    let idx = full_stmt.find("use ")?;
    let after = full_stmt[idx + 4..].trim();
    let without_semi = after.strip_suffix(';').unwrap_or(after).trim();
    Some(without_semi.to_string())
}

fn has_nested_use_group(tree: &str) -> bool {
    let bytes = tree.as_bytes();
    let mut brace_depth = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                brace_depth += 1;
                i += 1;
            }
            b'}' => {
                brace_depth = brace_depth.saturating_sub(1);
                i += 1;
            }
            b':' if brace_depth > 0 && i + 1 < bytes.len() && bytes[i + 1] == b':' => {
                return true;
            }
            _ => i += 1,
        }
    }
    false
}

fn has_disallowed_glob(stmt: &UseStatement, is_non_leaf: bool) -> bool {
    let compact: String = stmt.tree.chars().filter(|c| !c.is_whitespace()).collect();
    if !contains_glob_star(&compact) {
        return false;
    }

    // Exception 1: `use super::*;` in inline modules/tests.
    if compact == "super::*" {
        return false;
    }

    // Exception 2: `pub use submodule::*;` in non-leaf modules.
    if stmt.is_pub && stmt.depth_at_start == 0 && is_non_leaf {
        return false;
    }

    // Exception 3: `use Enum::*;` inside function/method bodies.
    if stmt.depth_at_start > 0 && is_enum_glob(&compact) {
        return false;
    }

    true
}

fn contains_glob_star(compact_tree: &str) -> bool {
    compact_tree == "*"
        || compact_tree.ends_with("::*")
        || compact_tree.contains("::*,")
        || compact_tree.contains("::*}")
        || compact_tree.contains("{*,")
        || compact_tree.contains(",*}")
        || compact_tree.contains(",*,")
}

fn is_enum_glob(compact_tree: &str) -> bool {
    let Some(prefix) = compact_tree.strip_suffix("::*") else {
        return false;
    };
    let last_segment = prefix.rsplit("::").next().unwrap_or("");
    last_segment
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_uppercase())
}

//! Detects non-leaf Rust modules that implement APIs instead of delegating to leaf modules.
//!
//! Aligns with the Google Rust Style Guide rule "Don't implement APIs in non-leaf modules":
//! non-leaf modules (`lib.rs`, parent `mod.rs`, or `.rs` files declaring external non-test
//! submodules) should hold module declarations and re-exports, with at most tiny glue code.

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::audit::checks::syntax;
use crate::audit::types::NonLeafImplFinding;
use crate::audit::walk;

/// Scans Rust source files and flags non-leaf modules whose implementation lines exceed
/// `max_non_leaf_lines`. Passing `0` enforces zero implementation items in non-leaf modules.
#[must_use]
pub fn check_non_leaf_impl(
    root: &Path,
    files: &[PathBuf],
    max_non_leaf_lines: usize,
) -> Vec<NonLeafImplFinding> {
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
        let rel = walk::rel_posix(file, root);
        if rel.starts_with("tests/") || rel.contains("/tests/") {
            continue;
        }
        let Ok(source) = fs::read_to_string(file) else {
            continue;
        };
        let lines = syntax::scan_rust_lines(&source);
        let submodules = syntax::collect_non_test_submodules(&lines);
        if submodules.is_empty() {
            continue;
        }

        let stats = analyze_non_leaf_body(&lines);
        let exceeds = if max_non_leaf_lines == 0 {
            stats.impl_lines > 0 || !stats.defined_items.is_empty()
        } else {
            stats.impl_lines > max_non_leaf_lines
        };

        if exceeds {
            findings.push(NonLeafImplFinding {
                path: rel,
                submodules,
                impl_lines: stats.impl_lines,
                defined_items: stats.defined_items,
            });
        }
    }

    findings.sort_by(|a, b| {
        b.impl_lines
            .cmp(&a.impl_lines)
            .then_with(|| a.path.cmp(&b.path))
    });
    findings
}

struct NonLeafStats {
    impl_lines: usize,
    defined_items: Vec<String>,
}

fn analyze_non_leaf_body(lines: &[syntax::CleanedLine]) -> NonLeafStats {
    static RE_MOD_DECL: OnceLock<Regex> = OnceLock::new();
    static RE_USE_START: OnceLock<Regex> = OnceLock::new();
    static RE_ITEM: OnceLock<Regex> = OnceLock::new();

    let re_mod_decl = RE_MOD_DECL.get_or_init(|| {
        Regex::new(r"^(?:pub(?:\([^)]*\))?\s+)?mod\s+[A-Za-z_][A-Za-z0-9_]*\s*;$")
            .expect("valid mod decl regex")
    });
    let re_use_start = RE_USE_START.get_or_init(|| {
        Regex::new(r"^(?:pub(?:\([^)]*\))?\s+)?(?:use|extern\s+crate)\s+")
            .expect("valid use/extern regex")
    });
    let re_item = RE_ITEM.get_or_init(|| {
        Regex::new(
            r"^(?:pub(?:\([^)]*\))?\s+)?(?:(?:async|const|unsafe)\s+)*(?:extern\s+\S+\s+)?(fn|struct|enum|trait|impl|type|const|static|mod|macro_rules!)\s*([A-Za-z_][A-Za-z0-9_]*)?",
        )
        .expect("valid rust item regex")
    });

    let mut impl_lines = 0usize;
    let mut defined_items = Vec::new();
    let mut in_use_stmt = false;
    let mut attr_bracket_depth = 0usize;
    let mut pending_skip_item = false;
    let mut skipping_block = false;

    for line in lines {
        let trimmed = line.code.trim();
        if trimmed.is_empty() {
            continue;
        }

        if skipping_block {
            if line.depth_after == 0 {
                skipping_block = false;
            }
            continue;
        }

        if attr_bracket_depth > 0 {
            attr_bracket_depth = update_bracket_depth(attr_bracket_depth, trimmed);
            continue;
        }

        if in_use_stmt {
            if line.depth_after == 0 && trimmed.ends_with(';') {
                in_use_stmt = false;
            }
            continue;
        }

        if line.depth_before == 0 {
            if trimmed.starts_with("#[") || trimmed.starts_with("#![") {
                if syntax::is_cfg_test_attr(trimmed) || syntax::is_cxx_bridge_attr(trimmed) {
                    pending_skip_item = true;
                }
                attr_bracket_depth = update_bracket_depth(0, trimmed);
                continue;
            }

            if re_mod_decl.is_match(trimmed) {
                pending_skip_item = false;
                continue;
            }

            if re_use_start.is_match(trimmed) {
                pending_skip_item = false;
                if !(line.depth_after == 0 && trimmed.ends_with(';')) {
                    in_use_stmt = true;
                }
                continue;
            }

            if pending_skip_item {
                pending_skip_item = false;
                if line.depth_after > 0 {
                    skipping_block = true;
                }
                continue;
            }

            if let Some(caps) = re_item.captures(trimmed) {
                let kind = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                let name = caps.get(2).map(|m| m.as_str()).unwrap_or("");
                let label = if name.is_empty() || kind == "impl" {
                    kind.to_string()
                } else {
                    format!("{kind} {name}")
                };
                if defined_items.len() < 16 {
                    defined_items.push(label);
                }
            }
        }

        impl_lines += 1;
    }

    NonLeafStats {
        impl_lines,
        defined_items,
    }
}

fn update_bracket_depth(mut depth: usize, text: &str) -> usize {
    for ch in text.chars() {
        match ch {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    depth
}

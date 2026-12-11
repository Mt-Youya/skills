//! Detects redundant parent-directory prefixes in filenames (`A/A-B`, `A/A_B`).

use std::path::{Path, PathBuf};

use crate::audit::checks::catalog;
use crate::audit::types::PrefixRepeatFinding;
use crate::audit::walk;

const GENERIC_PARENTS: &[&str] = &[
    "src",
    "lib",
    "app",
    "apps",
    "packages",
    "crates",
    "services",
    "modules",
    "routes",
    "pages",
    "components",
    "common",
    "layout",
    "base",
    "styles",
    "types",
    "stores",
    "server",
    "client",
    "public",
    "assets",
    "tests",
    "test",
    "bin",
    "cmd",
    "internal",
    "pkg",
    "scripts",
];

#[must_use]
pub fn check_prefix_repeat(root: &Path, files: &[PathBuf]) -> Vec<PrefixRepeatFinding> {
    let mut findings = Vec::new();
    for file in files {
        if file.is_symlink() || !walk::is_code_file(file) || walk::is_generated(file) {
            continue;
        }
        let Some(parent) = file
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
        else {
            continue;
        };
        if GENERIC_PARENTS.contains(&parent.to_ascii_lowercase().as_str()) {
            continue;
        }
        let fname = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let pnorm = parent.to_ascii_lowercase().replace('-', "_");
        let snorm = catalog::strip_test_suffix(fname)
            .to_ascii_lowercase()
            .replace('-', "_");
        if snorm.is_empty()
            || matches!(
                snorm.as_str(),
                "mod" | "index" | "page" | "tests" | "test" | "types"
            )
        {
            continue;
        }
        let kind = if snorm == pnorm || snorm.starts_with(&format!("{pnorm}_")) {
            Some("exact-or-prefix")
        } else if pnorm.ends_with('s') && pnorm.len() > 3 {
            let singular = &pnorm[..pnorm.len() - 1];
            if snorm.starts_with(&format!("{singular}_")) && snorm != singular {
                Some("singular-prefix")
            } else {
                None
            }
        } else {
            None
        };
        if let Some(kind_name) = kind {
            findings.push(PrefixRepeatFinding {
                path: walk::rel_posix(file, root),
                parent: parent.to_string(),
                kind: kind_name.to_string(),
            });
        }
    }
    findings
}

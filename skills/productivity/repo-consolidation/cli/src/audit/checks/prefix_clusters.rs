//! Detects flat directories accumulating clusters of files sharing a sub-domain prefix.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::audit::checks::catalog;
use crate::audit::types::PrefixClusterFinding;
use crate::audit::walk;

#[must_use]
pub fn check_prefix_clusters(
    root: &Path,
    files: &[PathBuf],
    min_cluster: usize,
) -> Vec<PrefixClusterFinding> {
    let mut by_dir: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for file in files {
        if file.is_symlink() || !walk::is_code_file(file) || walk::is_generated(file) {
            continue;
        }
        let fname = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(
            fname,
            "mod.rs" | "lib.rs" | "main.rs" | "page.tsx" | "index.ts" | "index.tsx"
        ) {
            continue;
        }
        if let Some(parent) = file.parent() {
            by_dir
                .entry(parent.to_path_buf())
                .or_default()
                .push(file.clone());
        }
    }

    let mut findings = Vec::new();
    for (dir, dir_files) in by_dir {
        let dname = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(dname, "routes" | "migrations" | "base") || dir_files.len() < min_cluster + 2 {
            continue;
        }
        let mut prefixes: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for file in &dir_files {
            let fname = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
            let sep = if matches!(ext, "rs" | "py" | "go") {
                '_'
            } else {
                '-'
            };
            let stem = catalog::strip_test_suffix(fname);
            if let Some((pref, _)) = stem.split_once(sep) {
                if pref.len() >= 3 && !matches!(pref, "use" | "get" | "set" | "test") {
                    prefixes
                        .entry(pref.to_string())
                        .or_default()
                        .push(fname.to_string());
                }
            }
        }
        for (prefix, mut members) in prefixes {
            let distinct: BTreeSet<String> = members
                .iter()
                .map(|m| catalog::strip_test_suffix(m))
                .collect();
            if members.len() >= min_cluster && distinct.len() >= 2 {
                members.sort();
                findings.push(PrefixClusterFinding {
                    dir: format!("{}/", walk::rel_posix(&dir, root)),
                    prefix,
                    files: members,
                });
            }
        }
    }
    findings
}

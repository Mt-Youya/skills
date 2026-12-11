//! Detects identical and same-role duplicated files across workspace units.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::audit::checks::catalog;
use crate::audit::types::{CrossDupFinding, CrossDupMember};
use crate::audit::walk;

#[must_use]
pub fn check_cross_dup(
    root: &Path,
    files: &[PathBuf],
    min_dup_lines: usize,
) -> Vec<CrossDupFinding> {
    let mut by_rel: BTreeMap<(String, String), Vec<CrossDupMember>> = BTreeMap::new();
    let mut by_hash: BTreeMap<String, Vec<CrossDupMember>> = BTreeMap::new();

    for file in files {
        if file.is_symlink() || !walk::is_code_file(file) || walk::is_generated(file) {
            continue;
        }
        let Ok(raw) = fs::read(file) else {
            continue;
        };
        let rel = walk::rel_posix(file, root);
        let lines = walk::count_lines(file);
        let digest = catalog::sha256_short(&raw);

        if let Some(key) = walk::find_unit_key(&rel) {
            let fname = Path::new(&key.inner)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if !matches!(
                fname,
                "mod.rs" | "lib.rs" | "main.rs" | "index.ts" | "index.tsx"
            ) {
                by_rel
                    .entry((key.group, key.inner))
                    .or_default()
                    .push(CrossDupMember {
                        unit: Some(key.unit),
                        path: rel.clone(),
                        lines,
                        hash: Some(digest.clone()),
                    });
            }
        }
        if lines >= min_dup_lines {
            by_hash.entry(digest).or_default().push(CrossDupMember {
                unit: None,
                path: rel,
                lines,
                hash: None,
            });
        }
    }

    let mut findings = Vec::new();
    let mut seen_groups: BTreeSet<Vec<String>> = BTreeSet::new();

    for ((group, inner), items) in by_rel {
        if items.iter().filter(|m| m.lines >= min_dup_lines).count() < 2 {
            continue;
        }
        let unique_hashes: BTreeSet<&str> =
            items.iter().filter_map(|m| m.hash.as_deref()).collect();
        let kind = if unique_hashes.len() == 1 {
            "IDENTICAL"
        } else {
            "SAME_ROLE"
        };
        let mut key: Vec<String> = items.iter().map(|m| m.path.clone()).collect();
        key.sort();
        seen_groups.insert(key);
        findings.push(CrossDupFinding {
            kind: kind.to_string(),
            group: Some(group),
            relative_path: Some(inner),
            hash: None,
            members: items,
        });
    }

    for (digest, items) in by_hash {
        if items.len() < 2 {
            continue;
        }
        let mut key: Vec<String> = items.iter().map(|m| m.path.clone()).collect();
        key.sort();
        if seen_groups.contains(&key) {
            continue;
        }
        findings.push(CrossDupFinding {
            kind: "IDENTICAL_CONTENT".to_string(),
            group: None,
            relative_path: None,
            hash: Some(digest),
            members: items,
        });
    }
    findings
}

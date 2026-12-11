//! Module and file target resolution inside scoped repository roots.

use anyhow::{bail, Result};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::Path;

use crate::audit::walk;

#[derive(Debug, Clone, Serialize)]
pub struct ResolvedCandidate {
    pub path: String,
    pub kind: String,
    pub lines: usize,
    pub workspace_unit: Option<String>,
    pub over_line_limit: bool,
    pub sibling_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResolveReport {
    pub query: String,
    pub matches: Vec<ResolvedCandidate>,
    pub ambiguous: bool,
}

/// Resolves a module name, filename, or relative path fragment into candidate repository files.
pub fn resolve_target(
    root: &Path,
    scopes: &[String],
    skip_dirs: &BTreeSet<String>,
    query: &str,
    max_lines: usize,
    limit: usize,
) -> Result<ResolveReport> {
    let trimmed = query.trim().replace('\\', "/");
    if trimmed.is_empty() {
        bail!("query cannot be empty");
    }
    let scope_roots = walk::collect_scope_roots(root, scopes);
    let tree = walk::walk_tree(&scope_roots, skip_dirs);
    let q_lower = trimmed.to_ascii_lowercase();

    let mut exact = Vec::new();
    let mut partial = Vec::new();

    for file in &tree.files {
        if file.is_symlink() {
            continue;
        }
        let rel = walk::rel_posix(file, root);
        let rel_lower = rel.to_ascii_lowercase();
        let fname = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let stem = file
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        let is_exact = rel_lower == q_lower || fname == q_lower || stem == q_lower;
        let is_partial = !is_exact && rel_lower.contains(&q_lower);
        if !is_exact && !is_partial {
            continue;
        }
        let lines = walk::count_lines(file);
        let unit = walk::find_unit_key(&rel).map(|k| format!("{}/{}", k.group, k.unit));
        let sibling_dir = file.parent().and_then(|p| {
            let s = file.file_stem()?.to_str()?;
            let d = p.join(s);
            d.is_dir()
                .then(|| format!("{}/", walk::rel_posix(&d, root)))
        });
        let candidate = ResolvedCandidate {
            path: rel,
            kind: if walk::is_code_file(file) {
                "code"
            } else {
                "file"
            }
            .to_string(),
            lines,
            workspace_unit: unit,
            over_line_limit: max_lines > 0 && lines > max_lines,
            sibling_dir,
        };
        if is_exact {
            exact.push(candidate);
        } else {
            partial.push(candidate);
        }
    }

    let mut matches = if !exact.is_empty() { exact } else { partial };
    matches.sort_by(|a, b| a.path.cmp(&b.path));
    if limit > 0 && matches.len() > limit {
        matches.truncate(limit);
    }
    let ambiguous = matches.len() > 1;
    Ok(ResolveReport {
        query: query.to_string(),
        matches,
        ambiguous,
    })
}

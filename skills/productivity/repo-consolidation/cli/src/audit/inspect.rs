use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::checks::{check_symlinks, sha256_short};
use super::walk::{
    collect_scope_roots, count_lines, find_unit_key, is_code_file, is_generated, rel_posix,
    walk_tree,
};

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

#[derive(Debug, Clone, Serialize)]
pub struct NumberedLine {
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InspectReport {
    pub path: String,
    pub total_lines: usize,
    pub bytes: usize,
    pub sha256_short: String,
    pub is_generated: bool,
    pub workspace_unit: Option<String>,
    pub from: usize,
    pub to: usize,
    pub read_to_eof: bool,
    pub next_from: Option<usize>,
    pub lines: Vec<NumberedLine>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiffPairReport {
    pub file_a: String,
    pub file_b: String,
    pub lines_a: usize,
    pub lines_b: usize,
    pub sha256_a: String,
    pub sha256_b: String,
    pub identical: bool,
    pub line_jaccard_similarity: f64,
    pub shared_nonblank_lines: usize,
    pub only_in_a_count: usize,
    pub only_in_b_count: usize,
    pub sample_only_in_a: Vec<String>,
    pub sample_only_in_b: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SymlinkFixAction {
    pub path: String,
    pub target: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixSymlinksReport {
    pub dry_run: bool,
    pub actions: Vec<SymlinkFixAction>,
}

fn ensure_within_root(root: &Path, raw_path: &str) -> Result<PathBuf> {
    let canon_root = root
        .canonicalize()
        .with_context(|| format!("failed to canonicalize root {}", root.display()))?;
    let candidate = Path::new(raw_path);
    let joined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        canon_root.join(candidate)
    };
    let canon = joined
        .canonicalize()
        .with_context(|| format!("path not found: {raw_path}"))?;
    if !canon.starts_with(&canon_root) {
        bail!("path escapes repository root: {raw_path}");
    }
    Ok(canon)
}

pub fn resolve_target(
    root: &Path,
    scopes: &[String],
    skip_dirs: &BTreeSet<String>,
    query: &str,
    max_lines: usize,
    limit: usize,
) -> Result<ResolveReport> {
    let q = query.trim().replace('\\', "/");
    if q.is_empty() {
        bail!("query cannot be empty");
    }
    let scope_roots = collect_scope_roots(root, scopes);
    let tree = walk_tree(&scope_roots, skip_dirs);
    let q_lower = q.to_ascii_lowercase();

    let mut exact = Vec::new();
    let mut partial = Vec::new();

    for file in &tree.files {
        if file.is_symlink() {
            continue;
        }
        let rel = rel_posix(file, root);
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
        let lines = count_lines(file);
        let unit = find_unit_key(&rel).map(|(g, u, _)| format!("{g}/{u}"));
        let sibling_dir = file.parent().and_then(|p| {
            let s = file.file_stem()?.to_str()?;
            let d = p.join(s);
            d.is_dir().then(|| format!("{}/", rel_posix(&d, root)))
        });
        let candidate = ResolvedCandidate {
            path: rel,
            kind: if is_code_file(file) { "code" } else { "file" }.to_string(),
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

pub fn inspect_file(
    root: &Path,
    raw_path: &str,
    from: usize,
    to: Option<usize>,
    limit: usize,
) -> Result<InspectReport> {
    let canon_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let path = ensure_within_root(&canon_root, raw_path)?;
    if !path.is_file() {
        bail!("not a regular file: {raw_path}");
    }
    let bytes = fs::read(&path).with_context(|| format!("failed to read {raw_path}"))?;
    let sha = sha256_short(&bytes);
    let text = String::from_utf8_lossy(&bytes);
    let all_lines: Vec<&str> = text.lines().collect();
    let total_lines = all_lines.len();

    let start = from.max(1);
    let cap = if limit == 0 { 200 } else { limit };
    let end = match to {
        Some(t) => t.min(total_lines).min(start.saturating_add(cap) - 1),
        None => total_lines.min(start.saturating_add(cap) - 1),
    };

    let mut lines = Vec::new();
    if start <= total_lines && start <= end {
        for (idx, line) in all_lines[(start - 1)..end].iter().enumerate() {
            lines.push(NumberedLine {
                line: start + idx,
                text: (*line).to_string(),
            });
        }
    }
    let read_to_eof = end >= total_lines;
    let next_from = (!read_to_eof).then_some(end + 1);
    let rel = rel_posix(&path, &canon_root);
    let unit = find_unit_key(&rel).map(|(g, u, _)| format!("{g}/{u}"));

    Ok(InspectReport {
        path: rel,
        total_lines,
        bytes: bytes.len(),
        sha256_short: sha,
        is_generated: is_generated(&path),
        workspace_unit: unit,
        from: start,
        to: end,
        read_to_eof,
        next_from,
        lines,
    })
}

pub fn diff_pair(root: &Path, file_a: &str, file_b: &str) -> Result<DiffPairReport> {
    let canon_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let pa = ensure_within_root(&canon_root, file_a)?;
    let pb = ensure_within_root(&canon_root, file_b)?;
    let ba = fs::read(&pa).with_context(|| format!("failed to read {file_a}"))?;
    let bb = fs::read(&pb).with_context(|| format!("failed to read {file_b}"))?;
    let sa = String::from_utf8_lossy(&ba);
    let sb = String::from_utf8_lossy(&bb);

    let set_a: BTreeSet<String> = sa
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    let set_b: BTreeSet<String> = sb
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    let shared = set_a.intersection(&set_b).count();
    let union = set_a.union(&set_b).count();
    let similarity = if union == 0 {
        1.0
    } else {
        ((shared as f64 / union as f64) * 10_000.0).round() / 10_000.0
    };
    let only_a: Vec<String> = set_a.difference(&set_b).cloned().collect();
    let only_b: Vec<String> = set_b.difference(&set_a).cloned().collect();

    Ok(DiffPairReport {
        file_a: rel_posix(&pa, &canon_root),
        file_b: rel_posix(&pb, &canon_root),
        lines_a: count_lines(&pa),
        lines_b: count_lines(&pb),
        sha256_a: sha256_short(&ba),
        sha256_b: sha256_short(&bb),
        identical: ba == bb,
        line_jaccard_similarity: similarity,
        shared_nonblank_lines: shared,
        only_in_a_count: only_a.len(),
        only_in_b_count: only_b.len(),
        sample_only_in_a: only_a.into_iter().take(10).collect(),
        sample_only_in_b: only_b.into_iter().take(10).collect(),
    })
}

pub fn fix_symlinks(
    root: &Path,
    scopes: &[String],
    skip_dirs: &BTreeSet<String>,
    specific_path: Option<&str>,
    dry_run: bool,
) -> Result<FixSymlinksReport> {
    let canon_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let scope_roots = collect_scope_roots(&canon_root, scopes);
    let tree = walk_tree(&scope_roots, skip_dirs);
    let degraded: Vec<_> = check_symlinks(&canon_root, &tree.files)
        .into_iter()
        .filter(|item| item.kind == "degraded-symlink")
        .filter(|item| specific_path.is_none_or(|p| item.path == p.replace('\\', "/")))
        .collect();

    let mut actions = Vec::new();
    for item in degraded {
        let full = canon_root.join(&item.path);
        if dry_run {
            actions.push(SymlinkFixAction {
                path: item.path,
                target: item.target,
                status: "would_restore_symlink".to_string(),
            });
            continue;
        }
        restore_relative_symlink(&full, &item.target)?;
        actions.push(SymlinkFixAction {
            path: item.path,
            target: item.target,
            status: "restored".to_string(),
        });
    }

    Ok(FixSymlinksReport { dry_run, actions })
}

#[cfg(unix)]
fn restore_relative_symlink(link_path: &Path, target: &str) -> Result<()> {
    fs::remove_file(link_path)
        .with_context(|| format!("failed to remove degraded file {}", link_path.display()))?;
    std::os::unix::fs::symlink(target, link_path)
        .with_context(|| format!("failed to create symlink {}", link_path.display()))?;
    Ok(())
}

#[cfg(not(unix))]
fn restore_relative_symlink(link_path: &Path, _target: &str) -> Result<()> {
    bail!(
        "restoring symlinks on non-Unix platforms requires elevated privileges ({})",
        link_path.display()
    )
}

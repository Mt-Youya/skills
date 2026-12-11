//! Pairwise duplicate comparison by SHA-256 hash and line-level Jaccard similarity.

use anyhow::Result;
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::audit::checks;
use crate::audit::path_guard;
use crate::audit::walk;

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

/// Compares two repository files for exact equality and non-blank line Jaccard overlap.
pub fn diff_pair(root: &Path, file_a: &str, file_b: &str) -> Result<DiffPairReport> {
    use anyhow::Context;

    let canon_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let path_a = path_guard::ensure_within_root(&canon_root, file_a)?;
    let path_b = path_guard::ensure_within_root(&canon_root, file_b)?;
    let bytes_a = fs::read(&path_a).with_context(|| format!("failed to read {file_a}"))?;
    let bytes_b = fs::read(&path_b).with_context(|| format!("failed to read {file_b}"))?;
    let text_a = String::from_utf8_lossy(&bytes_a);
    let text_b = String::from_utf8_lossy(&bytes_b);

    let set_a: BTreeSet<String> = text_a
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    let set_b: BTreeSet<String> = text_b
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
        file_a: walk::rel_posix(&path_a, &canon_root),
        file_b: walk::rel_posix(&path_b, &canon_root),
        lines_a: walk::count_lines(&path_a),
        lines_b: walk::count_lines(&path_b),
        sha256_a: checks::sha256_short(&bytes_a),
        sha256_b: checks::sha256_short(&bytes_b),
        identical: bytes_a == bytes_b,
        line_jaccard_similarity: similarity,
        shared_nonblank_lines: shared,
        only_in_a_count: only_a.len(),
        only_in_b_count: only_b.len(),
        sample_only_in_a: only_a.into_iter().take(10).collect(),
        sample_only_in_b: only_b.into_iter().take(10).collect(),
    })
}

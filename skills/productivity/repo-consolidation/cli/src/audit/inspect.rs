//! Bounded read-only file inspection with line numbering and metadata.

use anyhow::{bail, Result};
use serde::Serialize;
use std::fs;
use std::path::Path;

use crate::audit::checks;
use crate::audit::path_guard;
use crate::audit::walk;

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

/// Reads metadata and a bounded 1-based line slice from a repository file inside `root`.
pub fn inspect_file(
    root: &Path,
    raw_path: &str,
    from: usize,
    to: Option<usize>,
    limit: usize,
) -> Result<InspectReport> {
    use anyhow::Context;

    let canon_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let path = path_guard::ensure_within_root(&canon_root, raw_path)?;
    if !path.is_file() {
        bail!("not a regular file: {raw_path}");
    }
    let bytes = fs::read(&path).with_context(|| format!("failed to read {raw_path}"))?;
    let sha = checks::sha256_short(&bytes);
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
    let rel = walk::rel_posix(&path, &canon_root);
    let unit = walk::find_unit_key(&rel).map(|k| format!("{}/{}", k.group, k.unit));

    Ok(InspectReport {
        path: rel,
        total_lines,
        bytes: bytes.len(),
        sha256_short: sha,
        is_generated: walk::is_generated(&path),
        workspace_unit: unit,
        from: start,
        to: end,
        read_to_eof,
        next_from,
        lines,
    })
}

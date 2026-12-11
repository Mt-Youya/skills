//! Root-containment path verification for read and comparison commands.

use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

/// Canonicalizes `raw_path` relative to `root` and rejects paths escaping `root`.
pub fn ensure_within_root(root: &Path, raw_path: &str) -> Result<PathBuf> {
    use anyhow::Context;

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

//! Safe preview and restoration for plain-text degraded relative symlinks.

use anyhow::Result;
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::Path;

use crate::audit::checks;
use crate::audit::walk;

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

/// Previews or restores degraded plain-text relative symlinks inside `scopes`.
pub fn fix_symlinks(
    root: &Path,
    scopes: &[String],
    skip_dirs: &BTreeSet<String>,
    specific_path: Option<&str>,
    dry_run: bool,
) -> Result<FixSymlinksReport> {
    let canon_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let scope_roots = walk::collect_scope_roots(&canon_root, scopes);
    let tree = walk::walk_tree(&scope_roots, skip_dirs);
    let degraded: Vec<_> = checks::check_symlinks(&canon_root, &tree.files)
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
    use anyhow::Context;
    use std::fs;
    use std::os::unix::fs as unix_fs;

    fs::remove_file(link_path)
        .with_context(|| format!("failed to remove degraded file {}", link_path.display()))?;
    unix_fs::symlink(target, link_path)
        .with_context(|| format!("failed to create symlink {}", link_path.display()))?;
    Ok(())
}

#[cfg(not(unix))]
fn restore_relative_symlink(link_path: &Path, _target: &str) -> Result<()> {
    anyhow::bail!(
        "restoring symlinks on non-Unix platforms requires elevated privileges ({})",
        link_path.display()
    )
}

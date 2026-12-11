//! Detects broken symlinks and plain-text degraded relative symlinks.

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::audit::types::SymlinkFinding;
use crate::audit::walk;

#[must_use]
pub fn check_symlinks(root: &Path, files: &[PathBuf]) -> Vec<SymlinkFinding> {
    static RE_REL_LINK: OnceLock<Regex> = OnceLock::new();
    let re_rel = RE_REL_LINK.get_or_init(|| {
        Regex::new(r"^(?:\.\./|\./)[A-Za-z0-9._/\-]+$").expect("valid relative-symlink regex")
    });

    let mut findings = Vec::new();
    for file in files {
        let Ok(meta) = fs::symlink_metadata(file) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            if let Ok(target) = fs::read_link(file) {
                let resolved = file.parent().unwrap_or(root).join(&target);
                if !resolved.exists() {
                    findings.push(SymlinkFinding {
                        path: walk::rel_posix(file, root),
                        kind: "broken-symlink".to_string(),
                        target: target.to_string_lossy().into_owned(),
                    });
                }
            }
            continue;
        }
        let len = meta.len();
        if (4..=240).contains(&len) {
            let raw = walk::read_text_bounded(file, 256);
            let trimmed = raw.trim();
            if !trimmed.contains('\n') && re_rel.is_match(trimmed) {
                let candidate = file.parent().unwrap_or(root).join(trimmed);
                if candidate.exists() {
                    findings.push(SymlinkFinding {
                        path: walk::rel_posix(file, root),
                        kind: "degraded-symlink".to_string(),
                        target: trimmed.to_string(),
                    });
                }
            }
        }
    }
    findings
}

//! Detects split module pairs (`foo.rs + foo/` or `foo.py + foo/`).

use std::fs;
use std::path::{Path, PathBuf};

use crate::audit::types::ModulePairFinding;
use crate::audit::walk;

#[must_use]
pub fn check_module_pairs(root: &Path, dirs: &[PathBuf]) -> Vec<ModulePairFinding> {
    let mut findings = Vec::new();
    for dir in dirs {
        let Some(name) = dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(parent) = dir.parent() else {
            continue;
        };
        for ext in ["rs", "py"] {
            let sibling = parent.join(format!("{name}.{ext}"));
            if sibling.is_file() && !sibling.is_symlink() {
                let mut children: Vec<String> = fs::read_dir(dir)
                    .ok()
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter_map(|e| e.file_name().into_string().ok())
                    .filter(|n| !n.starts_with('.'))
                    .collect();
                children.sort();
                children.truncate(12);
                findings.push(ModulePairFinding {
                    file: walk::rel_posix(&sibling, root),
                    dir: format!("{}/", walk::rel_posix(dir, root)),
                    file_lines: walk::count_lines(&sibling),
                    children,
                });
            }
        }
    }
    findings
}

//! Enforces a single-file line budget across hand-written source and test files.

use std::path::{Path, PathBuf};

use crate::audit::types::LineLimitFinding;
use crate::audit::walk;

#[must_use]
pub fn check_line_limit(root: &Path, files: &[PathBuf], max_lines: usize) -> Vec<LineLimitFinding> {
    if max_lines == 0 {
        return Vec::new();
    }
    let mut findings: Vec<LineLimitFinding> = files
        .iter()
        .filter(|f| !f.is_symlink() && walk::is_code_file(f) && !walk::is_generated(f))
        .filter_map(|f| {
            let lines = walk::count_lines(f);
            (lines > max_lines).then(|| LineLimitFinding {
                path: walk::rel_posix(f, root),
                lines,
                over_by: lines - max_lines,
            })
        })
        .collect();
    findings.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.path.cmp(&b.path)));
    findings
}

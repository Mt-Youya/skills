//! Detects single-purpose thin re-export wrapper files outside module hubs.

use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::audit::checks::catalog;
use crate::audit::types::ThinWrapperFinding;
use crate::audit::walk;

#[must_use]
pub fn check_thin_wrappers(root: &Path, files: &[PathBuf]) -> Vec<ThinWrapperFinding> {
    static RE_RUST: OnceLock<Regex> = OnceLock::new();
    static RE_JS: OnceLock<Regex> = OnceLock::new();
    let re_rust = RE_RUST.get_or_init(|| {
        Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+.+;\s*$")
            .expect("valid rust re-export regex")
    });
    let re_js = RE_JS.get_or_init(|| {
        Regex::new(r#"^\s*export\s+(?:type\s+)?(?:\*|\{[^}]*\})\s+from\s+['"][^'"]+['"]\s*;?\s*$"#)
            .expect("valid js re-export regex")
    });

    let mut findings = Vec::new();
    for file in files {
        if file.is_symlink() || !walk::is_code_file(file) || walk::is_generated(file) {
            continue;
        }
        let fname = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(
            fname,
            "mod.rs" | "lib.rs" | "main.rs" | "index.ts" | "index.tsx" | "index.js" | "__init__.py"
        ) {
            continue;
        }
        let total_lines = walk::count_lines(file);
        if total_lines == 0 || total_lines > 12 {
            continue;
        }
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        let code_lines =
            catalog::strip_comments_and_blanks(&walk::read_text_bounded(file, 8_192), ext);
        if code_lines.is_empty() || code_lines.len() > 3 {
            continue;
        }
        let matcher = match ext {
            "rs" => Some(re_rust),
            "ts" | "tsx" | "js" | "mjs" => Some(re_js),
            _ => None,
        };
        if let Some(re) = matcher {
            if code_lines.iter().all(|line| re.is_match(line)) {
                findings.push(ThinWrapperFinding {
                    path: walk::rel_posix(file, root),
                    lines: total_lines,
                    statements: code_lines,
                });
            }
        }
    }
    findings
}

//! Check registry and shared text/hashing utilities.

use sha2::Sha256;
use std::fmt::Write as _;
use std::path::Path;

pub const ALL_CHECKS: &[&str] = &[
    "module-pairs",
    "prefix-repeat",
    "thin-wrappers",
    "cross-dup",
    "prefix-clusters",
    "line-limit",
    "symlinks",
    "non-leaf-impl",
    "rust-imports",
];

#[must_use]
pub fn strip_test_suffix(file_name: &str) -> String {
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    for suffix in [".test", ".spec", "_tests", "_test"] {
        if let Some(stripped) = stem.strip_suffix(suffix) {
            return stripped.to_string();
        }
    }
    stem.to_string()
}

#[must_use]
pub fn strip_comments_and_blanks(text: &str, ext: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_block = false;
    let c_like = matches!(
        ext,
        "rs" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "go"
    );
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if c_like {
            if in_block {
                if trimmed.contains("*/") {
                    in_block = false;
                }
                continue;
            }
            if trimmed.starts_with("/*") {
                if !trimmed.contains("*/") {
                    in_block = true;
                }
                continue;
            }
            if trimmed.starts_with("//") {
                continue;
            }
        } else if matches!(ext, "py" | "sh") && trimmed.starts_with('#') {
            continue;
        }
        out.push(trimmed.to_string());
    }
    out
}

#[must_use]
pub fn sha256_short(bytes: &[u8]) -> String {
    use sha2::Digest;

    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(12);
    for byte in &digest[..6] {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

//! Lightweight Rust lexical line scanner for structural checks.

use regex::Regex;
use std::sync::OnceLock;

/// One logical line of Rust source stripped of comments and string/char literal bodies.
#[derive(Debug, Clone)]
pub struct CleanedLine {
    pub line_number: usize,
    pub code: String,
    pub depth_before: usize,
    pub depth_after: usize,
}

#[derive(Default)]
struct LexState {
    block_comment_depth: usize,
    in_string: bool,
    raw_string_hashes: Option<usize>,
}

/// Scans Rust source lines, stripping comments and literal contents while tracking `{}` depth.
#[must_use]
pub fn scan_rust_lines(source: &str) -> Vec<CleanedLine> {
    let mut state = LexState::default();
    let mut depth = 0usize;
    let mut out = Vec::new();

    for (idx, raw) in source.lines().enumerate() {
        let code = strip_line(raw, &mut state);
        let depth_before = depth;
        for ch in code.chars() {
            match ch {
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        out.push(CleanedLine {
            line_number: idx + 1,
            code,
            depth_before,
            depth_after: depth,
        });
    }
    out
}

fn strip_line(line: &str, state: &mut LexState) -> String {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;

    while i < len {
        if state.block_comment_depth > 0 {
            if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                state.block_comment_depth += 1;
                i += 2;
            } else if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                state.block_comment_depth -= 1;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }

        if let Some(hashes) = state.raw_string_hashes {
            if bytes[i] == b'"' && has_n_hashes(bytes, i + 1, hashes) {
                state.raw_string_hashes = None;
                i += 1 + hashes;
            } else {
                i += 1;
            }
            continue;
        }

        if state.in_string {
            if bytes[i] == b'\\' && i + 1 < len {
                i += 2;
            } else if bytes[i] == b'"' {
                state.in_string = false;
                i += 1;
            } else {
                i += 1;
            }
            continue;
        }

        // Line comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            break;
        }

        // Block comment start
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            state.block_comment_depth = 1;
            i += 2;
            continue;
        }

        // Raw string literal: r"...", r#"..."#, br#"..."#, cr#"..."#
        if let Some((advance, hashes)) = match_raw_string_start(bytes, i) {
            state.raw_string_hashes = Some(hashes);
            out.push(' ');
            i += advance;
            continue;
        }

        // Regular string literal (or byte/c-string)
        if bytes[i] == b'"' {
            state.in_string = true;
            out.push(' ');
            i += 1;
            continue;
        }

        // Char literal (skip without confusing lifetimes like `'a`)
        if bytes[i] == b'\'' {
            if let Some(advance) = match_char_literal(bytes, i) {
                out.push(' ');
                i += advance;
                continue;
            }
        }

        // Preserve UTF-8 character verbatim
        let rest = &line[i..];
        if let Some(ch) = rest.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    out
}

fn has_n_hashes(bytes: &[u8], start: usize, count: usize) -> bool {
    start + count <= bytes.len() && bytes[start..start + count].iter().all(|&b| b == b'#')
}

fn match_raw_string_start(bytes: &[u8], i: usize) -> Option<(usize, usize)> {
    // Reject identifier suffixes like `str"..."` or `bar#`
    if i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_') {
        return None;
    }
    let mut pos = i;
    if matches!(bytes[pos], b'b' | b'c') && pos + 1 < bytes.len() && bytes[pos + 1] == b'r' {
        pos += 2;
    } else if bytes[pos] == b'r' {
        pos += 1;
    } else {
        return None;
    }
    let mut hashes = 0usize;
    while pos < bytes.len() && bytes[pos] == b'#' {
        hashes += 1;
        pos += 1;
    }
    if pos < bytes.len() && bytes[pos] == b'"' {
        Some((pos - i + 1, hashes))
    } else {
        None
    }
}

fn match_char_literal(bytes: &[u8], i: usize) -> Option<usize> {
    if i + 2 >= bytes.len() {
        return None;
    }
    if bytes[i + 1] == b'\\' {
        let mut pos = i + 2;
        if pos < bytes.len() {
            pos += 1;
        }
        while pos < bytes.len() && pos - i <= 12 {
            if bytes[pos] == b'\'' {
                return Some(pos - i + 1);
            }
            pos += 1;
        }
        return None;
    }
    // Single ASCII or UTF-8 scalar char literal `'x'`
    let rest = std::str::from_utf8(&bytes[i + 1..]).ok()?;
    let ch = rest.chars().next()?;
    if ch == '\'' {
        return None;
    }
    let close = i + 1 + ch.len_utf8();
    if close < bytes.len() && bytes[close] == b'\'' {
        Some(close - i + 1)
    } else {
        None
    }
}

/// Extracts external non-test child module names declared at crate/module top level.
#[must_use]
pub fn collect_non_test_submodules(lines: &[CleanedLine]) -> Vec<String> {
    static RE_MOD_DECL: OnceLock<Regex> = OnceLock::new();
    let re_mod = RE_MOD_DECL.get_or_init(|| {
        Regex::new(r"^(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;$")
            .expect("valid mod declaration regex")
    });

    let mut submodules = Vec::new();
    let mut pending_test_or_bridge = false;

    for line in lines {
        if line.depth_before != 0 {
            continue;
        }
        let trimmed = line.code.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("#[") || trimmed.starts_with("#![") {
            if is_cfg_test_attr(trimmed) || is_cxx_bridge_attr(trimmed) {
                pending_test_or_bridge = true;
            }
            continue;
        }
        if let Some(caps) = re_mod.captures(trimmed) {
            let name = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            if !pending_test_or_bridge && !matches!(name, "test" | "tests") {
                submodules.push(name.to_string());
            }
            pending_test_or_bridge = false;
            continue;
        }
        pending_test_or_bridge = false;
    }

    submodules
}

#[must_use]
pub fn is_cfg_test_attr(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    compact.contains("#[cfg(test)]")
        || compact.contains("#[cfg(all(") && compact.contains(",test")
        || compact.contains("#[cfg(all(test,")
}

#[must_use]
pub fn is_cxx_bridge_attr(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    compact.starts_with("#[cxx::bridge")
}

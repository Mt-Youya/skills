use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::types::{
    CrossDupFinding, CrossDupMember, LineLimitFinding, ModulePairFinding, PrefixClusterFinding,
    PrefixRepeatFinding, SymlinkFinding, ThinWrapperFinding,
};
use super::walk::{
    count_lines, find_unit_key, is_code_file, is_generated, read_text_bounded, rel_posix,
};

pub const ALL_CHECKS: &[&str] = &[
    "module-pairs",
    "prefix-repeat",
    "thin-wrappers",
    "cross-dup",
    "prefix-clusters",
    "line-limit",
    "symlinks",
];

const GENERIC_PARENTS: &[&str] = &[
    "src",
    "lib",
    "app",
    "apps",
    "packages",
    "crates",
    "services",
    "modules",
    "routes",
    "pages",
    "components",
    "common",
    "layout",
    "base",
    "styles",
    "types",
    "stores",
    "server",
    "client",
    "public",
    "assets",
    "tests",
    "test",
    "bin",
    "cmd",
    "internal",
    "pkg",
    "scripts",
];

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
                    file: rel_posix(&sibling, root),
                    dir: format!("{}/", rel_posix(dir, root)),
                    file_lines: count_lines(&sibling),
                    children,
                });
            }
        }
    }
    findings
}

pub fn check_prefix_repeat(root: &Path, files: &[PathBuf]) -> Vec<PrefixRepeatFinding> {
    let mut findings = Vec::new();
    for file in files {
        if file.is_symlink() || !is_code_file(file) || is_generated(file) {
            continue;
        }
        let Some(parent) = file
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
        else {
            continue;
        };
        if GENERIC_PARENTS.contains(&parent.to_ascii_lowercase().as_str()) {
            continue;
        }
        let fname = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let pnorm = parent.to_ascii_lowercase().replace('-', "_");
        let snorm = strip_test_suffix(fname)
            .to_ascii_lowercase()
            .replace('-', "_");
        if snorm.is_empty()
            || matches!(
                snorm.as_str(),
                "mod" | "index" | "page" | "tests" | "test" | "types"
            )
        {
            continue;
        }
        let kind = if snorm == pnorm || snorm.starts_with(&format!("{pnorm}_")) {
            Some("exact-or-prefix")
        } else if pnorm.ends_with('s') && pnorm.len() > 3 {
            let singular = &pnorm[..pnorm.len() - 1];
            if snorm.starts_with(&format!("{singular}_")) && snorm != singular {
                Some("singular-prefix")
            } else {
                None
            }
        } else {
            None
        };
        if let Some(k) = kind {
            findings.push(PrefixRepeatFinding {
                path: rel_posix(file, root),
                parent: parent.to_string(),
                kind: k.to_string(),
            });
        }
    }
    findings
}

fn strip_comments_and_blanks(text: &str, ext: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_block = false;
    let c_like = matches!(
        ext,
        "rs" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "go"
    );
    for raw in text.lines() {
        let s = raw.trim();
        if s.is_empty() {
            continue;
        }
        if c_like {
            if in_block {
                if s.contains("*/") {
                    in_block = false;
                }
                continue;
            }
            if s.starts_with("/*") {
                if !s.contains("*/") {
                    in_block = true;
                }
                continue;
            }
            if s.starts_with("//") {
                continue;
            }
        } else if matches!(ext, "py" | "sh") && s.starts_with('#') {
            continue;
        }
        out.push(s.to_string());
    }
    out
}

pub fn check_thin_wrappers(root: &Path, files: &[PathBuf]) -> Vec<ThinWrapperFinding> {
    static RE_RUST: OnceLock<Regex> = OnceLock::new();
    static RE_JS: OnceLock<Regex> = OnceLock::new();
    let re_rust = RE_RUST
        .get_or_init(|| Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+.+;\s*$").expect("regex"));
    let re_js = RE_JS.get_or_init(|| {
        Regex::new(r#"^\s*export\s+(?:type\s+)?(?:\*|\{[^}]*\})\s+from\s+['"][^'"]+['"]\s*;?\s*$"#)
            .expect("regex")
    });

    let mut findings = Vec::new();
    for file in files {
        if file.is_symlink() || !is_code_file(file) || is_generated(file) {
            continue;
        }
        let fname = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(
            fname,
            "mod.rs" | "lib.rs" | "main.rs" | "index.ts" | "index.tsx" | "index.js" | "__init__.py"
        ) {
            continue;
        }
        let total_lines = count_lines(file);
        if total_lines == 0 || total_lines > 12 {
            continue;
        }
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        let code_lines = strip_comments_and_blanks(&read_text_bounded(file, 8_192), ext);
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
                    path: rel_posix(file, root),
                    lines: total_lines,
                    statements: code_lines,
                });
            }
        }
    }
    findings
}

pub fn sha256_short(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(12);
    for b in &digest[..6] {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

pub fn check_cross_dup(
    root: &Path,
    files: &[PathBuf],
    min_dup_lines: usize,
) -> Vec<CrossDupFinding> {
    let mut by_rel: BTreeMap<(String, String), Vec<CrossDupMember>> = BTreeMap::new();
    let mut by_hash: BTreeMap<String, Vec<CrossDupMember>> = BTreeMap::new();

    for file in files {
        if file.is_symlink() || !is_code_file(file) || is_generated(file) {
            continue;
        }
        let Ok(raw) = fs::read(file) else {
            continue;
        };
        let rel = rel_posix(file, root);
        let lines = count_lines(file);
        let digest = sha256_short(&raw);

        if let Some((group, unit, inner)) = find_unit_key(&rel) {
            let fname = Path::new(&inner)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if !matches!(
                fname,
                "mod.rs" | "lib.rs" | "main.rs" | "index.ts" | "index.tsx"
            ) {
                by_rel
                    .entry((group, inner))
                    .or_default()
                    .push(CrossDupMember {
                        unit: Some(unit),
                        path: rel.clone(),
                        lines,
                        hash: Some(digest.clone()),
                    });
            }
        }
        if lines >= min_dup_lines {
            by_hash.entry(digest).or_default().push(CrossDupMember {
                unit: None,
                path: rel,
                lines,
                hash: None,
            });
        }
    }

    let mut findings = Vec::new();
    let mut seen_groups: BTreeSet<Vec<String>> = BTreeSet::new();

    for ((group, inner), items) in by_rel {
        if items.iter().filter(|m| m.lines >= min_dup_lines).count() < 2 {
            continue;
        }
        let unique_hashes: BTreeSet<&str> =
            items.iter().filter_map(|m| m.hash.as_deref()).collect();
        let kind = if unique_hashes.len() == 1 {
            "IDENTICAL"
        } else {
            "SAME_ROLE"
        };
        let mut key: Vec<String> = items.iter().map(|m| m.path.clone()).collect();
        key.sort();
        seen_groups.insert(key);
        findings.push(CrossDupFinding {
            kind: kind.to_string(),
            group: Some(group),
            relative_path: Some(inner),
            hash: None,
            members: items,
        });
    }

    for (digest, items) in by_hash {
        if items.len() < 2 {
            continue;
        }
        let mut key: Vec<String> = items.iter().map(|m| m.path.clone()).collect();
        key.sort();
        if seen_groups.contains(&key) {
            continue;
        }
        findings.push(CrossDupFinding {
            kind: "IDENTICAL_CONTENT".to_string(),
            group: None,
            relative_path: None,
            hash: Some(digest),
            members: items,
        });
    }
    findings
}

pub fn check_prefix_clusters(
    root: &Path,
    files: &[PathBuf],
    min_cluster: usize,
) -> Vec<PrefixClusterFinding> {
    let mut by_dir: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for file in files {
        if file.is_symlink() || !is_code_file(file) || is_generated(file) {
            continue;
        }
        let fname = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(
            fname,
            "mod.rs" | "lib.rs" | "main.rs" | "page.tsx" | "index.ts" | "index.tsx"
        ) {
            continue;
        }
        if let Some(parent) = file.parent() {
            by_dir
                .entry(parent.to_path_buf())
                .or_default()
                .push(file.clone());
        }
    }

    let mut findings = Vec::new();
    for (dir, dir_files) in by_dir {
        let dname = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(dname, "routes" | "migrations" | "base") || dir_files.len() < min_cluster + 2 {
            continue;
        }
        let mut prefixes: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for f in &dir_files {
            let fname = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("");
            let sep = if matches!(ext, "rs" | "py" | "go") {
                '_'
            } else {
                '-'
            };
            let stem = strip_test_suffix(fname);
            if let Some((pref, _)) = stem.split_once(sep) {
                if pref.len() >= 3 && !matches!(pref, "use" | "get" | "set" | "test") {
                    prefixes
                        .entry(pref.to_string())
                        .or_default()
                        .push(fname.to_string());
                }
            }
        }
        for (prefix, mut members) in prefixes {
            let distinct: BTreeSet<String> = members.iter().map(|m| strip_test_suffix(m)).collect();
            if members.len() >= min_cluster && distinct.len() >= 2 {
                members.sort();
                findings.push(PrefixClusterFinding {
                    dir: format!("{}/", rel_posix(&dir, root)),
                    prefix,
                    files: members,
                });
            }
        }
    }
    findings
}

pub fn check_line_limit(root: &Path, files: &[PathBuf], max_lines: usize) -> Vec<LineLimitFinding> {
    if max_lines == 0 {
        return Vec::new();
    }
    let mut findings: Vec<LineLimitFinding> = files
        .iter()
        .filter(|f| !f.is_symlink() && is_code_file(f) && !is_generated(f))
        .filter_map(|f| {
            let lines = count_lines(f);
            (lines > max_lines).then(|| LineLimitFinding {
                path: rel_posix(f, root),
                lines,
                over_by: lines - max_lines,
            })
        })
        .collect();
    findings.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.path.cmp(&b.path)));
    findings
}

pub fn check_symlinks(root: &Path, files: &[PathBuf]) -> Vec<SymlinkFinding> {
    static RE_REL_LINK: OnceLock<Regex> = OnceLock::new();
    let re_rel =
        RE_REL_LINK.get_or_init(|| Regex::new(r"^(?:\.\./|\./)[A-Za-z0-9._/\-]+$").expect("regex"));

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
                        path: rel_posix(file, root),
                        kind: "broken-symlink".to_string(),
                        target: target.to_string_lossy().into_owned(),
                    });
                }
            }
            continue;
        }
        let len = meta.len();
        if (4..=240).contains(&len) {
            let raw = read_text_bounded(file, 256);
            let trimmed = raw.trim();
            if !trimmed.contains('\n') && re_rel.is_match(trimmed) {
                let candidate = file.parent().unwrap_or(root).join(trimmed);
                if candidate.exists() {
                    findings.push(SymlinkFinding {
                        path: rel_posix(file, root),
                        kind: "degraded-symlink".to_string(),
                        target: trimmed.to_string(),
                    });
                }
            }
        }
    }
    findings
}

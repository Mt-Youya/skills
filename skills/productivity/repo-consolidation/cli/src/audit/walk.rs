//! Repository tree traversal, file classification, and workspace unit discovery.

use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const DEFAULT_SKIP_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    ".output",
    ".next",
    ".nuxt",
    ".tanstack",
    ".nitro",
    ".vinxi",
    ".turbo",
    ".venv",
    "venv",
    "__pycache__",
    "coverage",
    "vendor",
    "paraglide",
    ".scratch",
];

pub const CODE_EXTS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "go", "sh",
];

pub const WORKBENCH_ROOTS: &[&str] = &["apps", "packages", "crates", "services", "libs"];

#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceUnit {
    pub id: String,
    pub group: String,
    pub name: String,
    pub path: String,
    pub ecosystem: String,
    pub code_files: usize,
    pub total_lines: usize,
}

#[derive(Debug, Clone)]
pub struct ScannedTree {
    pub files: Vec<PathBuf>,
    pub dirs: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct UnitKey {
    pub group: String,
    pub unit: String,
    pub inner: String,
}

struct UnitAccumulator {
    group: String,
    name: String,
    dir: PathBuf,
    code_files: usize,
    total_lines: usize,
}

#[must_use]
pub fn default_skip_set(extra: &BTreeSet<String>) -> BTreeSet<String> {
    let mut set: BTreeSet<String> = DEFAULT_SKIP_DIRS.iter().map(|s| (*s).to_string()).collect();
    set.extend(extra.iter().cloned());
    set
}

#[must_use]
pub fn is_code_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| CODE_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
}

#[must_use]
pub fn is_generated(path: &Path) -> bool {
    static PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
    let pats = PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\.gen\.[a-z]+$").expect("valid generated-file regex"),
            Regex::new(r"(?i)\.generated\.[a-z]+$").expect("valid generated-file regex"),
            Regex::new(r"(?i)\.pb\.go$").expect("valid protobuf-go regex"),
            Regex::new(r"(?i)_pb2\.py$").expect("valid protobuf-python regex"),
            Regex::new(r"^routeTree\.gen\.ts$").expect("valid route-tree regex"),
        ]
    });
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    pats.iter().any(|re| re.is_match(name))
}

#[must_use]
pub fn count_lines(path: &Path) -> usize {
    match fs::read(path) {
        Ok(bytes) => {
            if bytes.is_empty() {
                0
            } else {
                let newlines = bytes.iter().filter(|&&b| b == b'\n').count();
                if bytes.last() == Some(&b'\n') {
                    newlines
                } else {
                    newlines + 1
                }
            }
        }
        Err(_) => 0,
    }
}

#[must_use]
pub fn read_text_bounded(path: &Path, max_bytes: usize) -> String {
    match fs::read(path) {
        Ok(mut bytes) => {
            if bytes.len() > max_bytes {
                bytes.truncate(max_bytes);
            }
            String::from_utf8_lossy(&bytes).into_owned()
        }
        Err(_) => String::new(),
    }
}

#[must_use]
pub fn rel_posix(path: &Path, root: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.to_string_lossy().replace('\\', "/")
}

#[must_use]
pub fn collect_scope_roots(root: &Path, scopes: &[String]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for raw in scopes {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "." {
            out.push(root.to_path_buf());
            continue;
        }
        let candidate = root.join(trimmed);
        if let Ok(canon) = candidate.canonicalize() {
            out.push(canon);
        } else if candidate.exists() {
            out.push(candidate);
        }
    }
    if out.is_empty() {
        out.push(root.to_path_buf());
    }
    out
}

#[must_use]
pub fn walk_tree(scope_roots: &[PathBuf], skip_dirs: &BTreeSet<String>) -> ScannedTree {
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    let mut seen_files = BTreeSet::new();
    let mut seen_dirs = BTreeSet::new();

    for base in scope_roots {
        if base.is_file() || base.is_symlink() {
            if seen_files.insert(base.clone()) {
                files.push(base.clone());
            }
            continue;
        }
        walk_dir_recursive(
            base,
            skip_dirs,
            &mut files,
            &mut dirs,
            &mut seen_files,
            &mut seen_dirs,
        );
    }

    ScannedTree { files, dirs }
}

fn walk_dir_recursive(
    dir: &Path,
    skip_dirs: &BTreeSet<String>,
    files: &mut Vec<PathBuf>,
    dirs: &mut Vec<PathBuf>,
    seen_files: &mut BTreeSet<PathBuf>,
    seen_dirs: &mut BTreeSet<PathBuf>,
) {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = read_dir.flatten().map(|e| e.path()).collect();
    entries.sort();

    for entry in entries {
        let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let Ok(meta) = fs::symlink_metadata(&entry) else {
            continue;
        };
        let ft = meta.file_type();
        if ft.is_symlink() {
            if seen_files.insert(entry.clone()) {
                files.push(entry);
            }
            continue;
        }
        if ft.is_dir() {
            if skip_dirs.contains(name) {
                continue;
            }
            if seen_dirs.insert(entry.clone()) {
                dirs.push(entry.clone());
            }
            walk_dir_recursive(&entry, skip_dirs, files, dirs, seen_files, seen_dirs);
        } else if ft.is_file() && seen_files.insert(entry.clone()) {
            files.push(entry);
        }
    }
}

#[must_use]
pub fn find_unit_key(rel_path: &str) -> Option<UnitKey> {
    let parts: Vec<&str> = rel_path.split('/').filter(|s| !s.is_empty()).collect();
    for (idx, part) in parts.iter().enumerate() {
        if WORKBENCH_ROOTS.contains(part) && idx + 2 < parts.len() {
            let group = parts[..=idx].join("/");
            let unit = parts[idx + 1].to_string();
            let mut rest = &parts[idx + 2..];
            if rest.first() == Some(&"src") && rest.len() >= 2 {
                rest = &rest[1..];
            }
            if matches!(rest.first().copied(), Some("routes" | "pages")) {
                return None;
            }
            return Some(UnitKey {
                group,
                unit,
                inner: rest.join("/"),
            });
        }
    }
    None
}

#[must_use]
pub fn discover_workspaces(root: &Path, skip_dirs: &BTreeSet<String>) -> Vec<WorkspaceUnit> {
    let tree = walk_tree(&[root.to_path_buf()], skip_dirs);
    let mut units: BTreeMap<String, UnitAccumulator> = BTreeMap::new();

    for dir in &tree.dirs {
        let rel = rel_posix(dir, root);
        let parts: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
        if parts.len() >= 2 && WORKBENCH_ROOTS.contains(&parts[parts.len() - 2]) {
            let group = parts[..parts.len() - 1].join("/");
            let name = parts[parts.len() - 1].to_string();
            let id = format!("{group}/{name}");
            units.entry(id).or_insert_with(|| UnitAccumulator {
                group,
                name,
                dir: dir.clone(),
                code_files: 0,
                total_lines: 0,
            });
        }
    }

    for file in &tree.files {
        if file.is_symlink() || !is_code_file(file) || is_generated(file) {
            continue;
        }
        let rel = rel_posix(file, root);
        let parts: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
        for idx in 0..parts.len().saturating_sub(2) {
            if WORKBENCH_ROOTS.contains(&parts[idx]) {
                let id = format!("{}/{}", parts[..=idx].join("/"), parts[idx + 1]);
                if let Some(entry) = units.get_mut(&id) {
                    entry.code_files += 1;
                    entry.total_lines += count_lines(file);
                }
                break;
            }
        }
    }

    units
        .into_iter()
        .map(|(id, acc)| WorkspaceUnit {
            id,
            group: acc.group,
            name: acc.name,
            path: rel_posix(&acc.dir, root),
            ecosystem: detect_ecosystem(&acc.dir),
            code_files: acc.code_files,
            total_lines: acc.total_lines,
        })
        .collect()
}

fn detect_ecosystem(dir: &Path) -> String {
    if dir.join("Cargo.toml").is_file() {
        "rust".to_string()
    } else if dir.join("package.json").is_file() {
        "node".to_string()
    } else if dir.join("go.mod").is_file() {
        "go".to_string()
    } else if dir.join("pyproject.toml").is_file() || dir.join("setup.py").is_file() {
        "python".to_string()
    } else {
        "unknown".to_string()
    }
}

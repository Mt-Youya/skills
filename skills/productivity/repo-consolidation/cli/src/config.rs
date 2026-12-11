//! Configuration loading and precedence resolution for `repo-audit`.

use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_MAX_LINES: usize = 500;
pub const DEFAULT_MIN_CLUSTER: usize = 3;
pub const DEFAULT_MIN_DUP_LINES: usize = 15;
pub const DEFAULT_MAX_NON_LEAF_LINES: usize = 20;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct FileConfig {
    pub max_lines: Option<usize>,
    pub min_cluster: Option<usize>,
    pub min_dup_lines: Option<usize>,
    pub max_non_leaf_lines: Option<usize>,
    pub exclude: Option<Vec<String>>,
    pub checks: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EffectiveConfig {
    pub max_lines: usize,
    pub min_cluster: usize,
    pub min_dup_lines: usize,
    pub max_non_leaf_lines: usize,
    pub extra_excludes: BTreeSet<String>,
    pub default_checks: Vec<String>,
    pub loaded_sources: Vec<ConfigSource>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConfigSource {
    pub kind: String,
    pub path: Option<String>,
    pub loaded: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct CliOverrides {
    pub max_lines: Option<usize>,
    pub min_cluster: Option<usize>,
    pub min_dup_lines: Option<usize>,
    pub max_non_leaf_lines: Option<usize>,
    pub exclude: Vec<String>,
    pub checks: Vec<String>,
}

#[must_use]
pub fn user_config_path() -> Option<PathBuf> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".repo-audit").join("config.toml"))
}

#[must_use]
pub fn project_config_path(root: &Path) -> PathBuf {
    root.join(".repo-audit.toml")
}

fn read_toml_config(path: &Path, kind: &str) -> (Option<FileConfig>, ConfigSource) {
    if !path.is_file() {
        return (
            None,
            ConfigSource {
                kind: kind.to_string(),
                path: Some(path.display().to_string()),
                loaded: false,
                note: None,
            },
        );
    }
    match fs::read_to_string(path) {
        Ok(raw) => match toml::from_str::<FileConfig>(&raw) {
            Ok(parsed) => (
                Some(parsed),
                ConfigSource {
                    kind: kind.to_string(),
                    path: Some(path.display().to_string()),
                    loaded: true,
                    note: None,
                },
            ),
            Err(err) => (
                None,
                ConfigSource {
                    kind: kind.to_string(),
                    path: Some(path.display().to_string()),
                    loaded: false,
                    note: Some(format!("parse error: {err}")),
                },
            ),
        },
        Err(err) => (
            None,
            ConfigSource {
                kind: kind.to_string(),
                path: Some(path.display().to_string()),
                loaded: false,
                note: Some(format!("read error: {err}")),
            },
        ),
    }
}

fn env_usize(name: &str) -> Option<usize> {
    env::var(name).ok()?.trim().parse().ok()
}

fn env_csv(name: &str) -> Option<Vec<String>> {
    let raw = env::var(name).ok()?;
    let list: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    if list.is_empty() {
        None
    } else {
        Some(list)
    }
}

/// Resolves config in precedence order:
/// CLI flags > environment variables > `<root>/.repo-audit.toml` > `~/.repo-audit/config.toml` > built-in defaults.
#[must_use]
pub fn resolve_config(root: &Path, overrides: &CliOverrides) -> EffectiveConfig {
    let mut cfg = EffectiveConfig {
        max_lines: DEFAULT_MAX_LINES,
        min_cluster: DEFAULT_MIN_CLUSTER,
        min_dup_lines: DEFAULT_MIN_DUP_LINES,
        max_non_leaf_lines: DEFAULT_MAX_NON_LEAF_LINES,
        extra_excludes: BTreeSet::new(),
        default_checks: vec!["all".to_string()],
        loaded_sources: Vec::new(),
    };

    if let Some(user_path) = user_config_path() {
        let (parsed, src) = read_toml_config(&user_path, "user_config");
        if let Some(fc) = parsed {
            apply_file_config(&mut cfg, fc);
        }
        cfg.loaded_sources.push(src);
    }

    let proj_path = project_config_path(root);
    let (parsed, src) = read_toml_config(&proj_path, "project_config");
    if let Some(fc) = parsed {
        apply_file_config(&mut cfg, fc);
    }
    cfg.loaded_sources.push(src);

    let mut env_used = false;
    if let Some(v) = env_usize("REPO_AUDIT_MAX_LINES") {
        cfg.max_lines = v;
        env_used = true;
    }
    if let Some(v) = env_usize("REPO_AUDIT_MIN_CLUSTER") {
        cfg.min_cluster = v;
        env_used = true;
    }
    if let Some(v) = env_usize("REPO_AUDIT_MIN_DUP_LINES") {
        cfg.min_dup_lines = v;
        env_used = true;
    }
    if let Some(v) = env_usize("REPO_AUDIT_MAX_NON_LEAF_LINES") {
        cfg.max_non_leaf_lines = v;
        env_used = true;
    }
    if let Some(list) = env_csv("REPO_AUDIT_EXCLUDE") {
        cfg.extra_excludes.extend(list);
        env_used = true;
    }
    if let Some(list) = env_csv("REPO_AUDIT_CHECKS") {
        cfg.default_checks = list;
        env_used = true;
    }
    cfg.loaded_sources.push(ConfigSource {
        kind: "env".to_string(),
        path: None,
        loaded: env_used,
        note: if env_used {
            Some("REPO_AUDIT_* overrides active".to_string())
        } else {
            None
        },
    });

    if let Some(v) = overrides.max_lines {
        cfg.max_lines = v;
    }
    if let Some(v) = overrides.min_cluster {
        cfg.min_cluster = v;
    }
    if let Some(v) = overrides.min_dup_lines {
        cfg.min_dup_lines = v;
    }
    if let Some(v) = overrides.max_non_leaf_lines {
        cfg.max_non_leaf_lines = v;
    }
    for ex in &overrides.exclude {
        cfg.extra_excludes.insert(ex.clone());
    }
    if !overrides.checks.is_empty() {
        cfg.default_checks = overrides.checks.clone();
    }

    cfg
}

fn apply_file_config(cfg: &mut EffectiveConfig, fc: FileConfig) {
    if let Some(v) = fc.max_lines {
        cfg.max_lines = v;
    }
    if let Some(v) = fc.min_cluster {
        cfg.min_cluster = v;
    }
    if let Some(v) = fc.min_dup_lines {
        cfg.min_dup_lines = v;
    }
    if let Some(v) = fc.max_non_leaf_lines {
        cfg.max_non_leaf_lines = v;
    }
    if let Some(list) = fc.exclude {
        cfg.extra_excludes.extend(list);
    }
    if let Some(list) = fc.checks {
        if !list.is_empty() {
            cfg.default_checks = list;
        }
    }
}

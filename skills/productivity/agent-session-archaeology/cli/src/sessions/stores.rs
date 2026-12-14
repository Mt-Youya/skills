use crate::storage::files;
use anyhow::{bail, Context, Result};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub const SOURCES: [&str; 11] = [
    "claude-code",
    "codex",
    "dsh",
    "magent",
    "agy",
    "copilot",
    "cursor",
    "grok-build",
    "pi",
    "hermes",
    "cline",
];

#[derive(Clone, Debug)]
pub struct StoreSpec {
    pub source: String,
    pub path: PathBuf,
}

pub fn parse(specs: &[String], home: &Path) -> Result<Vec<StoreSpec>> {
    let mut stores = Vec::new();
    let mut seen = BTreeSet::new();
    for spec in specs {
        let (raw_source, raw_path) = spec
            .split_once('=')
            .with_context(|| format!("--store expects SOURCE=PATH, got {spec:?}"))?;
        let source = match raw_source.trim() {
            "claude" => "claude-code".to_string(),
            "antigravity" => "agy".to_string(),
            "grok" | "grokbuild" => "grok-build".to_string(),
            other => other.to_string(),
        };
        if !SOURCES.contains(&source.as_str()) {
            bail!(
                "unknown --store source {source:?}; expected one of {}",
                SOURCES.join(", ")
            );
        }
        let raw_path = raw_path.trim();
        if raw_path.is_empty() {
            bail!("--store path is empty for source {source:?}");
        }
        let expanded = if raw_path == "~" {
            home.to_path_buf()
        } else if let Some(rest) = raw_path.strip_prefix("~/") {
            home.join(rest)
        } else {
            PathBuf::from(raw_path)
        };
        let path = files::absolute(&expanded)?;
        if !path.exists() {
            bail!("--store path does not exist: {}", path.display());
        }
        if seen.insert((source.clone(), path.clone())) {
            stores.push(StoreSpec { source, path });
        }
    }
    Ok(stores)
}

pub fn paths<'a>(stores: &'a [StoreSpec], source: &str) -> Vec<&'a PathBuf> {
    stores
        .iter()
        .filter(|store| store.source == source)
        .map(|store| &store.path)
        .collect()
}

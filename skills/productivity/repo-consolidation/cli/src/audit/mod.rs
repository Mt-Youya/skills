pub mod checks;
pub mod inspect;
pub mod types;
pub mod walk;

use anyhow::{bail, Result};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::Path;

use crate::config::EffectiveConfig;
use checks::{
    check_cross_dup, check_line_limit, check_module_pairs, check_prefix_clusters,
    check_prefix_repeat, check_symlinks, check_thin_wrappers, ALL_CHECKS,
};
use types::{
    CrossDupFinding, LineLimitFinding, ModulePairFinding, PrefixClusterFinding,
    PrefixRepeatFinding, SymlinkFinding, ThinWrapperFinding,
};
use walk::{collect_scope_roots, default_skip_set, walk_tree};

#[derive(Debug, Clone, Default, Serialize)]
pub struct AuditChecksOutput {
    #[serde(rename = "module-pairs", skip_serializing_if = "Option::is_none")]
    pub module_pairs: Option<Vec<ModulePairFinding>>,
    #[serde(rename = "prefix-repeat", skip_serializing_if = "Option::is_none")]
    pub prefix_repeat: Option<Vec<PrefixRepeatFinding>>,
    #[serde(rename = "thin-wrappers", skip_serializing_if = "Option::is_none")]
    pub thin_wrappers: Option<Vec<ThinWrapperFinding>>,
    #[serde(rename = "cross-dup", skip_serializing_if = "Option::is_none")]
    pub cross_dup: Option<Vec<CrossDupFinding>>,
    #[serde(rename = "prefix-clusters", skip_serializing_if = "Option::is_none")]
    pub prefix_clusters: Option<Vec<PrefixClusterFinding>>,
    #[serde(rename = "line-limit", skip_serializing_if = "Option::is_none")]
    pub line_limit: Option<Vec<LineLimitFinding>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symlinks: Option<Vec<SymlinkFinding>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    pub root: String,
    pub scopes: Vec<String>,
    pub max_lines: usize,
    pub scanned_files: usize,
    pub total_findings: usize,
    pub truncated: bool,
    pub checks: AuditChecksOutput,
}

pub fn validate_checks(checks: &[String]) -> Result<BTreeSet<String>> {
    let mut enabled = BTreeSet::new();
    let mut unknown = Vec::new();
    for raw in checks {
        let c = raw.trim();
        if c.is_empty() {
            continue;
        }
        if c == "all" {
            for name in ALL_CHECKS {
                enabled.insert((*name).to_string());
            }
        } else if ALL_CHECKS.contains(&c) {
            enabled.insert(c.to_string());
        } else {
            unknown.push(c.to_string());
        }
    }
    if !unknown.is_empty() {
        bail!(
            "unknown check(s): {} (valid: {}, all)",
            unknown.join(", "),
            ALL_CHECKS.join(", ")
        );
    }
    if enabled.is_empty() {
        for name in ALL_CHECKS {
            enabled.insert((*name).to_string());
        }
    }
    Ok(enabled)
}

fn truncate_vec<T>(mut items: Vec<T>, limit: Option<usize>, truncated: &mut bool) -> Vec<T> {
    if let Some(lim) = limit {
        if lim > 0 && items.len() > lim {
            items.truncate(lim);
            *truncated = true;
        }
    }
    items
}

pub fn run_scan(
    root: &Path,
    scopes: &[String],
    checks: &[String],
    cfg: &EffectiveConfig,
    limit: Option<usize>,
) -> Result<AuditReport> {
    let enabled = validate_checks(checks)?;
    let skip_dirs = default_skip_set(&cfg.extra_excludes);
    let effective_scopes = if scopes.is_empty() {
        vec![".".to_string()]
    } else {
        scopes.to_vec()
    };
    let scope_roots = collect_scope_roots(root, &effective_scopes);
    let tree = walk_tree(&scope_roots, &skip_dirs);

    let mut out = AuditChecksOutput::default();
    let mut total_findings = 0usize;
    let mut truncated = false;

    if enabled.contains("module-pairs") {
        let v = check_module_pairs(root, &tree.dirs);
        total_findings += v.len();
        out.module_pairs = Some(truncate_vec(v, limit, &mut truncated));
    }
    if enabled.contains("prefix-repeat") {
        let v = check_prefix_repeat(root, &tree.files);
        total_findings += v.len();
        out.prefix_repeat = Some(truncate_vec(v, limit, &mut truncated));
    }
    if enabled.contains("thin-wrappers") {
        let v = check_thin_wrappers(root, &tree.files);
        total_findings += v.len();
        out.thin_wrappers = Some(truncate_vec(v, limit, &mut truncated));
    }
    if enabled.contains("cross-dup") {
        let v = check_cross_dup(root, &tree.files, cfg.min_dup_lines);
        total_findings += v.len();
        out.cross_dup = Some(truncate_vec(v, limit, &mut truncated));
    }
    if enabled.contains("prefix-clusters") {
        let v = check_prefix_clusters(root, &tree.files, cfg.min_cluster);
        total_findings += v.len();
        out.prefix_clusters = Some(truncate_vec(v, limit, &mut truncated));
    }
    if enabled.contains("line-limit") {
        let v = check_line_limit(root, &tree.files, cfg.max_lines);
        total_findings += v.len();
        out.line_limit = Some(truncate_vec(v, limit, &mut truncated));
    }
    if enabled.contains("symlinks") {
        let v = check_symlinks(root, &tree.files);
        total_findings += v.len();
        out.symlinks = Some(truncate_vec(v, limit, &mut truncated));
    }

    Ok(AuditReport {
        root: root.display().to_string(),
        scopes: effective_scopes,
        max_lines: cfg.max_lines,
        scanned_files: tree.files.len(),
        total_findings,
        truncated,
        checks: out,
    })
}

//! Scoped structural scan orchestration and check selection.

use anyhow::{bail, Result};
use std::collections::BTreeSet;
use std::path::Path;

use crate::audit::checks;
use crate::audit::checks::ALL_CHECKS;
use crate::audit::report::{AuditChecksOutput, AuditReport};
use crate::audit::walk;
use crate::config::EffectiveConfig;

/// Validates requested check names and expands `"all"` into the full check set.
pub fn validate_checks(selected: &[String]) -> Result<BTreeSet<String>> {
    let mut enabled = BTreeSet::new();
    let mut unknown = Vec::new();
    for raw in selected {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "all" {
            for name in ALL_CHECKS {
                enabled.insert((*name).to_string());
            }
        } else if ALL_CHECKS.contains(&trimmed) {
            enabled.insert(trimmed.to_string());
        } else {
            unknown.push(trimmed.to_string());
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
    if let Some(cap) = limit {
        if cap > 0 && items.len() > cap {
            items.truncate(cap);
            *truncated = true;
        }
    }
    items
}

/// Executes all enabled structural checks within the requested repository scopes.
pub fn run_scan(
    root: &Path,
    scopes: &[String],
    selected_checks: &[String],
    cfg: &EffectiveConfig,
    limit: Option<usize>,
) -> Result<AuditReport> {
    let enabled = validate_checks(selected_checks)?;
    let skip_dirs = walk::default_skip_set(&cfg.extra_excludes);
    let effective_scopes = if scopes.is_empty() {
        vec![".".to_string()]
    } else {
        scopes.to_vec()
    };
    let scope_roots = walk::collect_scope_roots(root, &effective_scopes);
    let tree = walk::walk_tree(&scope_roots, &skip_dirs);

    let mut out = AuditChecksOutput::default();
    let mut total_findings = 0usize;
    let mut truncated = false;

    if enabled.contains("module-pairs") {
        let findings = checks::check_module_pairs(root, &tree.dirs);
        total_findings += findings.len();
        out.module_pairs = Some(truncate_vec(findings, limit, &mut truncated));
    }
    if enabled.contains("prefix-repeat") {
        let findings = checks::check_prefix_repeat(root, &tree.files);
        total_findings += findings.len();
        out.prefix_repeat = Some(truncate_vec(findings, limit, &mut truncated));
    }
    if enabled.contains("thin-wrappers") {
        let findings = checks::check_thin_wrappers(root, &tree.files);
        total_findings += findings.len();
        out.thin_wrappers = Some(truncate_vec(findings, limit, &mut truncated));
    }
    if enabled.contains("cross-dup") {
        let findings = checks::check_cross_dup(root, &tree.files, cfg.min_dup_lines);
        total_findings += findings.len();
        out.cross_dup = Some(truncate_vec(findings, limit, &mut truncated));
    }
    if enabled.contains("prefix-clusters") {
        let findings = checks::check_prefix_clusters(root, &tree.files, cfg.min_cluster);
        total_findings += findings.len();
        out.prefix_clusters = Some(truncate_vec(findings, limit, &mut truncated));
    }
    if enabled.contains("line-limit") {
        let findings = checks::check_line_limit(root, &tree.files, cfg.max_lines);
        total_findings += findings.len();
        out.line_limit = Some(truncate_vec(findings, limit, &mut truncated));
    }
    if enabled.contains("symlinks") {
        let findings = checks::check_symlinks(root, &tree.files);
        total_findings += findings.len();
        out.symlinks = Some(truncate_vec(findings, limit, &mut truncated));
    }
    if enabled.contains("non-leaf-impl") {
        let findings = checks::check_non_leaf_impl(root, &tree.files, cfg.max_non_leaf_lines);
        total_findings += findings.len();
        out.non_leaf_impl = Some(truncate_vec(findings, limit, &mut truncated));
    }
    if enabled.contains("rust-imports") {
        let findings = checks::check_rust_imports(root, &tree.files);
        total_findings += findings.len();
        out.rust_imports = Some(truncate_vec(findings, limit, &mut truncated));
    }

    Ok(AuditReport {
        root: root.display().to_string(),
        scopes: effective_scopes,
        max_lines: cfg.max_lines,
        max_non_leaf_lines: cfg.max_non_leaf_lines,
        scanned_files: tree.files.len(),
        total_findings,
        truncated,
        checks: out,
    })
}

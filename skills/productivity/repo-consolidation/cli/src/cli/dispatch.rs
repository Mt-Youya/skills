//! Subcommand dispatch translating parsed CLI args into structured command outcomes.

use anyhow::{bail, Result};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

use crate::audit::diff_pair;
use crate::audit::fix_symlinks;
use crate::audit::inspect;
use crate::audit::resolve;
use crate::audit::scan;
use crate::audit::walk;
use crate::audit::walk::WorkspaceUnit;
use crate::cli::args::{Cli, Command, FixCommand, WorkspacesCommand};
use crate::cli::format;
use crate::config;
use crate::config::{CliOverrides, EffectiveConfig};

#[derive(Serialize)]
struct AuthStatus {
    required: bool,
    source: &'static str,
}

#[derive(Serialize)]
struct DoctorReport {
    version: &'static str,
    mode: &'static str,
    auth: AuthStatus,
    root: String,
    root_exists: bool,
    git_repo: bool,
    workspace_units: usize,
    config: EffectiveConfig,
}

#[derive(Serialize)]
struct WorkspacesListReport {
    root: String,
    count: usize,
    truncated: bool,
    units: Vec<WorkspaceUnit>,
}

pub struct CommandOutcome {
    pub exit_code: i32,
    pub json_data: Value,
    pub text_output: String,
    pub error_message: Option<String>,
}

fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn resolve_root(raw: &str) -> Result<PathBuf> {
    let path = Path::new(raw);
    if !path.is_dir() {
        bail!("root directory not found: {}", path.display());
    }
    Ok(path.canonicalize().unwrap_or_else(|_| path.to_path_buf()))
}

pub fn dispatch(cli: Cli) -> Result<CommandOutcome> {
    match cli.command {
        Command::Doctor(args) => {
            let root = Path::new(&args.root);
            let root_exists = root.is_dir();
            let canon = if root_exists {
                root.canonicalize().unwrap_or_else(|_| root.to_path_buf())
            } else {
                root.to_path_buf()
            };
            let cfg = config::resolve_config(&canon, &CliOverrides::default());
            let skip = walk::default_skip_set(&cfg.extra_excludes);
            let units = if root_exists {
                walk::discover_workspaces(&canon, &skip).len()
            } else {
                0
            };
            let report = DoctorReport {
                version: env!("CARGO_PKG_VERSION"),
                mode: "offline",
                auth: AuthStatus {
                    required: false,
                    source: "not_required",
                },
                root: canon.display().to_string(),
                root_exists,
                git_repo: canon.join(".git").exists(),
                workspace_units: units,
                config: cfg,
            };
            let text_output = serde_json::to_string_pretty(&report)? + "\n";
            Ok(CommandOutcome {
                exit_code: if root_exists { 0 } else { 1 },
                json_data: serde_json::to_value(&report)?,
                text_output,
                error_message: (!root_exists)
                    .then(|| format!("root directory not found: {}", args.root)),
            })
        }
        Command::Workspaces { action } => match action {
            WorkspacesCommand::List(args) => {
                let root = resolve_root(&args.root)?;
                let overrides = CliOverrides {
                    exclude: split_csv(&args.exclude),
                    ..Default::default()
                };
                let cfg = config::resolve_config(&root, &overrides);
                let skip = walk::default_skip_set(&cfg.extra_excludes);
                let mut units = walk::discover_workspaces(&root, &skip);
                let total = units.len();
                let mut truncated = false;
                if args.limit > 0 && units.len() > args.limit {
                    units.truncate(args.limit);
                    truncated = true;
                }
                let text_output = format::format_workspaces_text(&units);
                let report = WorkspacesListReport {
                    root: root.display().to_string(),
                    count: total,
                    truncated,
                    units,
                };
                Ok(CommandOutcome {
                    exit_code: 0,
                    json_data: serde_json::to_value(&report)?,
                    text_output,
                    error_message: None,
                })
            }
        },
        Command::Scan(args) => {
            let root = resolve_root(&args.root)?;
            let overrides = CliOverrides {
                max_lines: args.max_lines,
                min_cluster: args.min_cluster,
                min_dup_lines: args.min_dup_lines,
                max_non_leaf_lines: args.max_non_leaf_lines,
                exclude: split_csv(&args.exclude),
                checks: args.checks.as_deref().map(split_csv).unwrap_or_default(),
            };
            let cfg = config::resolve_config(&root, &overrides);
            let scopes = split_csv(&args.scope);
            let limit = (args.limit > 0).then_some(args.limit);
            let report = scan::run_scan(&root, &scopes, &cfg.default_checks, &cfg, limit)?;
            let failed = args.fail_on_findings && report.total_findings > 0;
            let text_output = format::format_scan_markdown(&report);
            Ok(CommandOutcome {
                exit_code: if failed { 1 } else { 0 },
                json_data: serde_json::to_value(&report)?,
                text_output,
                error_message: failed
                    .then(|| format!("{} structural finding(s) detected", report.total_findings)),
            })
        }
        Command::Check(args) => {
            let root = resolve_root(&args.root)?;
            let overrides = CliOverrides {
                max_lines: args.max_lines,
                min_cluster: args.min_cluster,
                min_dup_lines: args.min_dup_lines,
                max_non_leaf_lines: args.max_non_leaf_lines,
                exclude: split_csv(&args.exclude),
                checks: vec![args.category.clone()],
            };
            let cfg = config::resolve_config(&root, &overrides);
            let scopes = split_csv(&args.scope);
            let limit = (args.limit > 0).then_some(args.limit);
            let report = scan::run_scan(&root, &scopes, &cfg.default_checks, &cfg, limit)?;
            let failed = args.fail_on_findings && report.total_findings > 0;
            let text_output = format::format_scan_markdown(&report);
            Ok(CommandOutcome {
                exit_code: if failed { 1 } else { 0 },
                json_data: serde_json::to_value(&report)?,
                text_output,
                error_message: failed.then(|| {
                    format!(
                        "{} finding(s) in check `{}`",
                        report.total_findings, args.category
                    )
                }),
            })
        }
        Command::Resolve(args) => {
            let root = resolve_root(&args.root)?;
            let overrides = CliOverrides {
                max_lines: args.max_lines,
                exclude: split_csv(&args.exclude),
                ..Default::default()
            };
            let cfg = config::resolve_config(&root, &overrides);
            let skip = walk::default_skip_set(&cfg.extra_excludes);
            let scopes = split_csv(&args.scope);
            let report = resolve::resolve_target(
                &root,
                &scopes,
                &skip,
                &args.query,
                cfg.max_lines,
                args.limit,
            )?;
            let text_output = format::format_resolve_text(&report);
            Ok(CommandOutcome {
                exit_code: 0,
                json_data: serde_json::to_value(&report)?,
                text_output,
                error_message: None,
            })
        }
        Command::Inspect(args) => {
            let root = resolve_root(&args.root)?;
            let report = inspect::inspect_file(&root, &args.path, args.from, args.to, args.limit)?;
            let text_output = format::format_inspect_text(&report);
            Ok(CommandOutcome {
                exit_code: 0,
                json_data: serde_json::to_value(&report)?,
                text_output,
                error_message: None,
            })
        }
        Command::DiffPair(args) => {
            let root = resolve_root(&args.root)?;
            let report = diff_pair::diff_pair(&root, &args.file_a, &args.file_b)?;
            let text_output = format::format_diff_pair_text(&report);
            Ok(CommandOutcome {
                exit_code: 0,
                json_data: serde_json::to_value(&report)?,
                text_output,
                error_message: None,
            })
        }
        Command::Fix { action } => match action {
            FixCommand::Symlinks(args) => {
                let root = resolve_root(&args.root)?;
                let overrides = CliOverrides {
                    exclude: split_csv(&args.exclude),
                    ..Default::default()
                };
                let cfg = config::resolve_config(&root, &overrides);
                let skip = walk::default_skip_set(&cfg.extra_excludes);
                let scopes = split_csv(&args.scope);
                let report = fix_symlinks::fix_symlinks(
                    &root,
                    &scopes,
                    &skip,
                    args.path.as_deref(),
                    args.dry_run,
                )?;
                let text_output = format::format_fix_symlinks_text(&report);
                Ok(CommandOutcome {
                    exit_code: 0,
                    json_data: serde_json::to_value(&report)?,
                    text_output,
                    error_message: None,
                })
            }
        },
    }
}

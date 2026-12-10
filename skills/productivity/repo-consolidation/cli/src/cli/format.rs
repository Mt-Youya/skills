use crate::audit::inspect::{DiffPairReport, FixSymlinksReport, InspectReport, ResolveReport};
use crate::audit::walk::WorkspaceUnit;
use crate::audit::AuditReport;

pub fn format_scan_markdown(report: &AuditReport) -> String {
    let mut lines = vec![
        "# Repository Consolidation Audit".to_string(),
        format!("- Root: `{}`", report.root),
        format!("- Scope: `{}`", report.scopes.join(", ")),
        format!("- Scanned files: {}", report.scanned_files),
        format!("- Line limit threshold: {}", report.max_lines),
        format!("- Total findings: {}", report.total_findings),
        String::new(),
    ];

    if let Some(items) = &report.checks.module_pairs {
        lines.push(format!("## module-pairs ({})", items.len()));
        if items.is_empty() {
            lines.push("- None".to_string());
        } else {
            for item in items {
                lines.push(format!(
                    "- `{}` ({}L) + `{}` ({})",
                    item.file,
                    item.file_lines,
                    item.dir,
                    item.children.join(", ")
                ));
            }
        }
        lines.push(String::new());
    }

    if let Some(items) = &report.checks.prefix_repeat {
        lines.push(format!("## prefix-repeat ({})", items.len()));
        if items.is_empty() {
            lines.push("- None".to_string());
        } else {
            for item in items {
                lines.push(format!(
                    "- `{}` ({}, parent `{}`)",
                    item.path, item.kind, item.parent
                ));
            }
        }
        lines.push(String::new());
    }

    if let Some(items) = &report.checks.thin_wrappers {
        lines.push(format!("## thin-wrappers ({})", items.len()));
        if items.is_empty() {
            lines.push("- None".to_string());
        } else {
            for item in items {
                let first = item.statements.first().map(String::as_str).unwrap_or("");
                lines.push(format!("- `{}` ({}L): `{first}`", item.path, item.lines));
            }
        }
        lines.push(String::new());
    }

    if let Some(items) = &report.checks.cross_dup {
        lines.push(format!("## cross-dup ({})", items.len()));
        if items.is_empty() {
            lines.push("- None".to_string());
        } else {
            for item in items {
                let label = item
                    .relative_path
                    .as_deref()
                    .or(item.hash.as_deref())
                    .unwrap_or("");
                let members: Vec<String> = item
                    .members
                    .iter()
                    .map(|m| format!("`{}` ({}L)", m.path, m.lines))
                    .collect();
                lines.push(format!(
                    "- [{}] `{label}`: {}",
                    item.kind,
                    members.join(", ")
                ));
            }
        }
        lines.push(String::new());
    }

    if let Some(items) = &report.checks.prefix_clusters {
        lines.push(format!("## prefix-clusters ({})", items.len()));
        if items.is_empty() {
            lines.push("- None".to_string());
        } else {
            for item in items {
                lines.push(format!(
                    "- `{}` prefix `{}` ({} files): {}",
                    item.dir,
                    item.prefix,
                    item.files.len(),
                    item.files.join(", ")
                ));
            }
        }
        lines.push(String::new());
    }

    if let Some(items) = &report.checks.line_limit {
        lines.push(format!("## line-limit ({})", items.len()));
        if items.is_empty() {
            lines.push("- None".to_string());
        } else {
            for item in items {
                lines.push(format!(
                    "- `{}`: {} lines (+{})",
                    item.path, item.lines, item.over_by
                ));
            }
        }
        lines.push(String::new());
    }

    if let Some(items) = &report.checks.symlinks {
        lines.push(format!("## symlinks ({})", items.len()));
        if items.is_empty() {
            lines.push("- None".to_string());
        } else {
            for item in items {
                lines.push(format!(
                    "- `{}` ({} -> `{}`)",
                    item.path, item.kind, item.target
                ));
            }
        }
        lines.push(String::new());
    }

    lines.join("\n")
}

pub fn format_workspaces_text(units: &[WorkspaceUnit]) -> String {
    if units.is_empty() {
        return "No workspace units discovered.\n".to_string();
    }
    let mut out = format!(
        "{:<28} {:<10} {:>6} {:>8}  {}\n",
        "ID", "ECOSYSTEM", "FILES", "LINES", "PATH"
    );
    for u in units {
        out.push_str(&format!(
            "{:<28} {:<10} {:>6} {:>8}  {}\n",
            u.id, u.ecosystem, u.code_files, u.total_lines, u.path
        ));
    }
    out
}

pub fn format_resolve_text(report: &ResolveReport) -> String {
    if report.matches.is_empty() {
        return format!("No matches for `{}`.\n", report.query);
    }
    let mut out = format!(
        "Matches for `{}` ({}, ambiguous={}):\n",
        report.query,
        report.matches.len(),
        report.ambiguous
    );
    for m in &report.matches {
        out.push_str(&format!(
            "- `{}` ({}L, over_limit={})\n",
            m.path, m.lines, m.over_line_limit
        ));
    }
    out
}

pub fn format_inspect_text(report: &InspectReport) -> String {
    let mut out = format!(
        "# {} ({} lines, {} bytes, sha256:{})\n",
        report.path, report.total_lines, report.bytes, report.sha256_short
    );
    for line in &report.lines {
        out.push_str(&format!("{:>5} | {}\n", line.line, line.text));
    }
    if let Some(next) = report.next_from {
        out.push_str(&format!("... truncated; continue with --from {next}\n"));
    }
    out
}

pub fn format_diff_pair_text(report: &DiffPairReport) -> String {
    format!(
        "Compare `{}` ({}L, {}) vs `{}` ({}L, {})\n- identical: {}\n- line_jaccard_similarity: {:.4}\n- shared_nonblank_lines: {}\n- only_in_a: {}, only_in_b: {}\n",
        report.file_a,
        report.lines_a,
        report.sha256_a,
        report.file_b,
        report.lines_b,
        report.sha256_b,
        report.identical,
        report.line_jaccard_similarity,
        report.shared_nonblank_lines,
        report.only_in_a_count,
        report.only_in_b_count
    )
}

pub fn format_fix_symlinks_text(report: &FixSymlinksReport) -> String {
    if report.actions.is_empty() {
        return "No degraded symlinks found.\n".to_string();
    }
    let mut out = format!(
        "Symlink actions (dry_run={}, count={}):\n",
        report.dry_run,
        report.actions.len()
    );
    for a in &report.actions {
        out.push_str(&format!(
            "- [{}] `{}` -> `{}`\n",
            a.status, a.path, a.target
        ));
    }
    out
}

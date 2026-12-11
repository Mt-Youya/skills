//! Clap command definitions and CLI argument structures.

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "repo-audit",
    version,
    about = "Offline composable CLI for repository structure auditing and consolidation.",
    long_about = "Discover workspace units, audit structural smells (module-pairs, prefix-repeat, thin-wrappers, cross-dup, prefix-clusters, line-limit, symlinks, non-leaf-impl, rust-imports), resolve modules, inspect bounded file slices, compare duplicate pairs, and safely preview symlink restoration."
)]
pub struct Cli {
    /// Emit one stable JSON envelope to stdout (errors also use JSON)
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Probe environment, workspace layout, config files, and offline mode
    Doctor(RootArgs),

    /// Discover top-level workspace units (apps/*, packages/*, crates/*, services/*)
    Workspaces {
        #[command(subcommand)]
        action: WorkspacesCommand,
    },

    /// Run a read-only structural audit across one or more checks
    Scan(ScanArgs),

    /// Run a single focused structural check by category name
    Check(CheckArgs),

    /// Resolve a module name, filename, or relative path into canonical target info
    Resolve(ResolveArgs),

    /// Read exact metadata and a bounded line slice from a repository file (raw escape hatch)
    Inspect(InspectArgs),

    /// Compare two suspected duplicate files for identity and line-level overlap
    DiffPair(DiffPairArgs),

    /// Narrow, explicit write commands (always preview with --dry-run first)
    Fix {
        #[command(subcommand)]
        action: FixCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum WorkspacesCommand {
    /// List discovered monorepo units with ecosystem, code file count, and total lines
    List(WorkspacesListArgs),
}

#[derive(Debug, Subcommand)]
pub enum FixCommand {
    /// Restore plain-text degraded symlinks back into real relative symlinks
    Symlinks(FixSymlinksArgs),
}

#[derive(Debug, Args)]
pub struct RootArgs {
    /// Repository root directory
    #[arg(long, default_value = ".")]
    pub root: String,
}

#[derive(Debug, Args)]
pub struct WorkspacesListArgs {
    /// Repository root directory
    #[arg(long, default_value = ".")]
    pub root: String,

    /// Extra comma-separated directory names to skip
    #[arg(long, default_value = "")]
    pub exclude: String,

    /// Max workspace units to return (0 = unlimited)
    #[arg(long, default_value_t = 100)]
    pub limit: usize,
}

#[derive(Debug, Args)]
pub struct ScanArgs {
    /// Repository root directory
    #[arg(long, default_value = ".")]
    pub root: String,

    /// Comma-separated subpaths relative to root
    #[arg(long, default_value = ".")]
    pub scope: String,

    /// Comma-separated checks (module-pairs, prefix-repeat, thin-wrappers, cross-dup, prefix-clusters, line-limit, symlinks, non-leaf-impl, rust-imports, or all)
    #[arg(long)]
    pub checks: Option<String>,

    /// Maximum allowed lines per hand-written code/test file (0 disables)
    #[arg(long)]
    pub max_lines: Option<usize>,

    /// Maximum implementation lines allowed in a non-leaf Rust module (0 enforces strict declaration/re-export only)
    #[arg(long)]
    pub max_non_leaf_lines: Option<usize>,

    /// Extra comma-separated directory names to skip
    #[arg(long, default_value = "")]
    pub exclude: String,

    /// Minimum files sharing a prefix in one directory to flag prefix-clusters
    #[arg(long)]
    pub min_cluster: Option<usize>,

    /// Minimum lines per file for cross-package duplicate detection
    #[arg(long)]
    pub min_dup_lines: Option<usize>,

    /// Cap items returned per check category (0 = unlimited)
    #[arg(long, default_value_t = 0)]
    pub limit: usize,

    /// Exit with code 1 if any findings are detected
    #[arg(long)]
    pub fail_on_findings: bool,
}

#[derive(Debug, Args)]
pub struct CheckArgs {
    /// Check category: module-pairs | prefix-repeat | thin-wrappers | cross-dup | prefix-clusters | line-limit | symlinks | non-leaf-impl | rust-imports
    pub category: String,

    /// Repository root directory
    #[arg(long, default_value = ".")]
    pub root: String,

    /// Comma-separated subpaths relative to root
    #[arg(long, default_value = ".")]
    pub scope: String,

    /// Maximum allowed lines per file (used by line-limit)
    #[arg(long)]
    pub max_lines: Option<usize>,

    /// Maximum implementation lines allowed in a non-leaf Rust module (used by non-leaf-impl)
    #[arg(long)]
    pub max_non_leaf_lines: Option<usize>,

    /// Extra comma-separated directory names to skip
    #[arg(long, default_value = "")]
    pub exclude: String,

    /// Minimum files sharing a prefix (used by prefix-clusters)
    #[arg(long)]
    pub min_cluster: Option<usize>,

    /// Minimum lines per file (used by cross-dup)
    #[arg(long)]
    pub min_dup_lines: Option<usize>,

    /// Cap items returned (0 = unlimited)
    #[arg(long, default_value_t = 0)]
    pub limit: usize,

    /// Exit with code 1 if any findings are detected
    #[arg(long)]
    pub fail_on_findings: bool,
}

#[derive(Debug, Args)]
pub struct ResolveArgs {
    /// Module name, filename, or relative path fragment
    pub query: String,

    /// Repository root directory
    #[arg(long, default_value = ".")]
    pub root: String,

    /// Comma-separated subpaths relative to root
    #[arg(long, default_value = ".")]
    pub scope: String,

    /// Extra comma-separated directory names to skip
    #[arg(long, default_value = "")]
    pub exclude: String,

    /// Line-limit threshold for flagging over_line_limit
    #[arg(long)]
    pub max_lines: Option<usize>,

    /// Maximum matches to return
    #[arg(long, default_value_t = 20)]
    pub limit: usize,
}

#[derive(Debug, Args)]
pub struct InspectArgs {
    /// File path relative to root (or absolute path inside root)
    pub path: String,

    /// Repository root directory
    #[arg(long, default_value = ".")]
    pub root: String,

    /// 1-based starting line number
    #[arg(long, default_value_t = 1)]
    pub from: usize,

    /// Optional inclusive ending line number
    #[arg(long)]
    pub to: Option<usize>,

    /// Maximum number of lines to return per call
    #[arg(long, default_value_t = 200)]
    pub limit: usize,
}

#[derive(Debug, Args)]
pub struct DiffPairArgs {
    /// First file path (relative to root)
    pub file_a: String,

    /// Second file path (relative to root)
    pub file_b: String,

    /// Repository root directory
    #[arg(long, default_value = ".")]
    pub root: String,
}

#[derive(Debug, Args)]
pub struct FixSymlinksArgs {
    /// Repository root directory
    #[arg(long, default_value = ".")]
    pub root: String,

    /// Comma-separated subpaths relative to root
    #[arg(long, default_value = ".")]
    pub scope: String,

    /// Optional single file path to target instead of all degraded symlinks in scope
    #[arg(long)]
    pub path: Option<String>,

    /// Extra comma-separated directory names to skip
    #[arg(long, default_value = "")]
    pub exclude: String,

    /// Preview planned symlink restorations without touching the filesystem
    #[arg(long)]
    pub dry_run: bool,
}

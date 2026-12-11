//! Repository structure auditing, workspace discovery, file inspection, and symlink repair.

pub mod checks;
pub mod diff_pair;
pub mod fix_symlinks;
pub mod inspect;
pub mod path_guard;
pub mod report;
pub mod resolve;
pub mod scan;
pub mod types;
pub mod walk;

pub use report::{AuditChecksOutput, AuditReport};
pub use scan::{run_scan, validate_checks};

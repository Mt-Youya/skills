//! Top-level audit report structures.

use serde::Serialize;

use crate::audit::types::{
    CrossDupFinding, LineLimitFinding, ModulePairFinding, NonLeafImplFinding, PrefixClusterFinding,
    PrefixRepeatFinding, RustImportFinding, SymlinkFinding, ThinWrapperFinding,
};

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
    #[serde(rename = "non-leaf-impl", skip_serializing_if = "Option::is_none")]
    pub non_leaf_impl: Option<Vec<NonLeafImplFinding>>,
    #[serde(rename = "rust-imports", skip_serializing_if = "Option::is_none")]
    pub rust_imports: Option<Vec<RustImportFinding>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    pub root: String,
    pub scopes: Vec<String>,
    pub max_lines: usize,
    pub max_non_leaf_lines: usize,
    pub scanned_files: usize,
    pub total_findings: usize,
    pub truncated: bool,
    pub checks: AuditChecksOutput,
}

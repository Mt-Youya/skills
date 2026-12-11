//! Serializable finding types emitted by structural audit checks.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ModulePairFinding {
    pub file: String,
    pub dir: String,
    pub file_lines: usize,
    pub children: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrefixRepeatFinding {
    pub path: String,
    pub parent: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThinWrapperFinding {
    pub path: String,
    pub lines: usize,
    pub statements: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CrossDupMember {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    pub path: String,
    pub lines: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CrossDupFinding {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    pub members: Vec<CrossDupMember>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrefixClusterFinding {
    pub dir: String,
    pub prefix: String,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LineLimitFinding {
    pub path: String,
    pub lines: usize,
    pub over_by: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SymlinkFinding {
    pub path: String,
    pub kind: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NonLeafImplFinding {
    pub path: String,
    pub submodules: Vec<String>,
    pub impl_lines: usize,
    pub defined_items: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RustImportFinding {
    pub path: String,
    pub line: usize,
    pub kind: String,
    pub statement: String,
}

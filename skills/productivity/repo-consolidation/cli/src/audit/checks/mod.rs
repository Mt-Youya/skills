//! Structural audit checks for multi-language and Google Rust Style Guide conformance.

pub mod catalog;
pub mod cross_dup;
pub mod line_limit;
pub mod module_pairs;
pub mod non_leaf_impl;
pub mod prefix_clusters;
pub mod prefix_repeat;
pub mod rust_imports;
pub mod symlinks;
pub mod syntax;
pub mod thin_wrappers;

pub use catalog::{sha256_short, strip_test_suffix, ALL_CHECKS};
pub use cross_dup::check_cross_dup;
pub use line_limit::check_line_limit;
pub use module_pairs::check_module_pairs;
pub use non_leaf_impl::check_non_leaf_impl;
pub use prefix_clusters::check_prefix_clusters;
pub use prefix_repeat::check_prefix_repeat;
pub use rust_imports::check_rust_imports;
pub use symlinks::check_symlinks;
pub use thin_wrappers::check_thin_wrappers;

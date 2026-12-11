//! Command-line argument parsing, dispatch, formatting, and top-level runner.

pub mod args;
pub mod dispatch;
pub mod format;
pub mod runner;

pub use runner::run;

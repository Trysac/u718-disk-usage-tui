#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

/// Terminal application state and rendering.
pub mod app;
/// Command-line entry point.
pub mod cli;
/// JSON export of a scan tree.
pub mod exporter;
/// Filesystem scanning.
pub mod scanner;
/// Human-readable size formatting and name escaping.
pub mod units;

pub use app::{App, Key};
pub use exporter::export_json;
pub use scanner::{Node, ScanIssue, ScanOptions, Tree, scan};
pub use units::{escape_name, format_size};

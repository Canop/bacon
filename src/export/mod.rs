mod export_config;
mod export_settings;
mod exporter;
#[cfg(test)]
mod exporter_tests;
mod exports_settings;

pub use {
    export_config::*,
    export_settings::*,
    exporter::*,
    exports_settings::*,
};

use std::path::PathBuf;

/// What an export did
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportOutcome {
    /// A file was written, at this path (as configured)
    Written(PathBuf),
    /// The job has no report yet
    NoReport,
    /// The job's analyzer didn't build this export
    NotBuiltByAnalyzer,
}

use {
    schemars::JsonSchema,
    serde::Deserialize,
    std::path::PathBuf,
};

pub const ANALYSIS_EXPORT_NAME: &str = "analysis";
pub const JSON_REPORT_EXPORT_NAME: &str = "json-report";
pub const LOCATIONS_EXPORT_NAME: &str = "locations";
pub const RAW_OUTPUT_EXPORT_NAME: &str = "raw-output";

/// Export backend.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Exporter {
    /// The analyzer is tasked with doing an export while analyzing the
    /// command output
    #[serde(alias = "analyser")]
    Analyzer,
    /// This exporter doesn't exist at the moment
    #[serde(alias = "analyzis")]
    Analysis,
    /// Emit a machine-readable JSON report for the mission.
    #[serde(alias = "json-report")]
    JsonReport,
    /// Produce a list of file locations for editors or other tools.
    Locations,
    /// Write the lines received from the command, each one after a tag
    /// telling whether it comes from stdout or stderr.
    #[serde(alias = "raw-output")]
    RawOutput,
}

impl Exporter {
    /// Returns the exporter of the export with this name, when none is specified.
    pub fn default_exporter_of_export(name: &str) -> Option<Self> {
        match name {
            ANALYSIS_EXPORT_NAME => Some(Self::Analysis),
            JSON_REPORT_EXPORT_NAME => Some(Self::JsonReport),
            LOCATIONS_EXPORT_NAME => Some(Self::Locations),
            RAW_OUTPUT_EXPORT_NAME => Some(Self::RawOutput),
            _ => None,
        }
    }
    /// Returns the name of the export using this exporter when none is specified.
    pub fn default_export_name(self) -> Option<&'static str> {
        match self {
            Self::Analyzer => None,
            Self::Analysis => Some(ANALYSIS_EXPORT_NAME),
            Self::JsonReport => Some(JSON_REPORT_EXPORT_NAME),
            Self::Locations => Some(LOCATIONS_EXPORT_NAME),
            Self::RawOutput => Some(RAW_OUTPUT_EXPORT_NAME),
        }
    }
    pub fn default_path(self) -> PathBuf {
        PathBuf::from(match self {
            Self::Analyzer => "bacon-analyser.json",
            Self::Analysis => "bacon-analysis.json",
            Self::JsonReport => "bacon-report.json",
            Self::Locations => ".bacon-locations",
            Self::RawOutput => "bacon-raw-output.txt",
        })
    }
    /// Returns the default line format, empty when the exporter has no use of it.
    pub fn default_line_format(self) -> String {
        match self {
            Self::Locations => "{kind} {path}:{line}:{column} {message}".to_string(),
            _ => String::new(),
        }
    }
}

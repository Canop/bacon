use {
    crate::*,
    anyhow::bail,
    std::{
        fs::File,
        io::{
            BufWriter,
            Write,
        },
        path::PathBuf,
    },
};

/// Settings for one export
#[derive(Debug, Clone)]
pub struct ExportSettings {
    pub exporter: Exporter,
    pub auto: bool,
    pub path: PathBuf,
    pub line_format: String,
}
impl ExportSettings {
    pub fn with_defaults(
        exporter: Exporter,
        auto: bool,
    ) -> Self {
        Self {
            exporter,
            auto,
            path: exporter.default_path(),
            line_format: exporter.default_line_format(),
        }
    }
    /// Returns the absolute path of the export file
    pub fn absolute_path(
        &self,
        mission: &Mission<'_>,
    ) -> PathBuf {
        if self.path.is_relative() {
            mission.package_directory.join(&self.path)
        } else {
            self.path.clone()
        }
    }
    pub fn do_export(
        &self,
        name: &str,
        state: &MissionState<'_, '_>,
    ) -> anyhow::Result<ExportOutcome> {
        let path = self.absolute_path(&state.mission);
        match (self.exporter, state.cmd_result.report()) {
            (Exporter::RawOutput, _) => {
                let mut file = BufWriter::new(File::create(&path)?);
                write!(file, "{}", state.raw_output)?;
                file.flush()?;
            }
            (_, None) => {
                return Ok(ExportOutcome::NoReport);
            }
            (Exporter::Analyzer, Some(report)) => {
                let Some(export) = report.analyzer_exports.get(name) else {
                    return Ok(ExportOutcome::NotBuiltByAnalyzer);
                };
                std::fs::write(&path, export)?;
            }
            (Exporter::Analysis, Some(_)) => {
                bail!("Analysis export not currently implemented");
            }
            (Exporter::JsonReport, Some(report)) => {
                let json = serde_json::to_string_pretty(&report)?;
                std::fs::write(&path, json)?;
            }
            (Exporter::Locations, Some(report)) => {
                let mut file = BufWriter::new(File::create(path)?);
                report.write_locations(&mut file, &state.mission, &self.line_format)?;
                file.flush()?;
            }
        }
        Ok(ExportOutcome::Written(self.path.clone()))
    }
}

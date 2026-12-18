use {
    crate::*,
    anyhow::bail,
    std::{
        fs::File,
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
    pub fn do_export(
        &self,
        name: &str,
        state: &MissionState<'_, '_>,
    ) -> anyhow::Result<ExportOutcome> {
        let path = if self.path.is_relative() {
            state.mission.package_directory.join(&self.path)
        } else {
            self.path.clone()
        };
        let Some(report) = state.cmd_result.report() else {
            return Ok(ExportOutcome::NoReport);
        };
        match self.exporter {
            Exporter::Analyzer => {
                let Some(export) = report.analyzer_exports.get(name) else {
                    return Ok(ExportOutcome::NotBuiltByAnalyzer);
                };
                std::fs::write(&path, export)?;
            }
            Exporter::Analysis => {
                bail!("Analysis export not currently implemented");
            }
            Exporter::JsonReport => {
                let json = serde_json::to_string_pretty(&report)?;
                std::fs::write(&path, json)?;
            }
            Exporter::Locations => {
                let mut file = File::create(path)?;
                report.write_locations(&mut file, &state.mission, &self.line_format)?;
            }
        }
        Ok(ExportOutcome::Written(self.path.clone()))
    }
}

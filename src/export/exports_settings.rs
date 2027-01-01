use {
    crate::*,
    std::collections::HashMap,
};

/// Settings for all exports
#[derive(Debug, Clone)]
pub struct ExportsSettings {
    pub exports: HashMap<String, ExportSettings>,
}

/// The `raw-output` export is available without configuration,
/// and not automatic.
impl Default for ExportsSettings {
    fn default() -> Self {
        let mut exports = HashMap::new();
        exports.insert(
            RAW_OUTPUT_EXPORT_NAME.to_string(),
            ExportSettings::with_defaults(Exporter::RawOutput, false),
        );
        Self { exports }
    }
}

impl ExportsSettings {
    /// Returns the export with this name, creating it as automatic
    /// if it doesn't exist
    fn get_or_create_auto_export(
        &mut self,
        name: &str,
        exporter: Exporter,
    ) -> &mut ExportSettings {
        self.exports
            .entry(name.to_string())
            .or_insert_with(|| ExportSettings::with_defaults(exporter, true))
    }

    pub fn set_locations_export_auto(
        &mut self,
        enabled: bool,
    ) {
        self.get_or_create_auto_export(LOCATIONS_EXPORT_NAME, Exporter::Locations)
            .auto = enabled;
    }

    pub fn do_auto_exports(
        &self,
        state: &MissionState<'_, '_>,
    ) {
        for (name, export) in &self.exports {
            if export.auto {
                match export.do_export(name, state) {
                    Ok(outcome) => info!("auto export {name:?}: {outcome:?}"),
                    Err(e) => error!("error while exporting {name:?}: {e:?}"),
                }
            }
        }
    }

    /// Do the export with this name
    pub fn do_named_export(
        &self,
        requested_name: &str,
        state: &MissionState<'_, '_>,
    ) -> anyhow::Result<ExportOutcome> {
        let Some(export) = self.exports.get(requested_name) else {
            anyhow::bail!("no export named {requested_name:?}");
        };
        export.do_export(requested_name, state)
    }

    /// We apply different parts of the config, matching
    /// different generations of the config format:
    ///
    /// - the `exports map` (current)
    /// - the `export object` (deprecated since 2.22.0)
    /// - the `export_locations` field (deprecated since 2.9.0)
    ///
    /// FIXME Should we prevent having two exporters with the
    /// same path ?
    pub fn apply_config(
        &mut self,
        config: &Config,
    ) {
        // normal [exports] map
        for (name, ec) in &config.exports {
            if let Some(e) = self.exports.get_mut(name) {
                if let Some(exporter) = ec.exporter {
                    e.exporter = exporter;
                }
                if let Some(b) = ec.auto {
                    e.auto = b;
                }
                if let Some(p) = &ec.path {
                    e.path.clone_from(p);
                }
                if let Some(lf) = &ec.line_format {
                    e.line_format.clone_from(lf);
                }
                continue;
            }
            let exporter = ec
                .exporter
                .or_else(|| Exporter::default_exporter_of_export(name))
                .unwrap_or_else(|| {
                    warn!("Exporter not specified for export {name:?}, using 'locations'");
                    Exporter::Locations
                });
            let mut export = ExportSettings::with_defaults(exporter, ec.auto.unwrap_or(true));
            if let Some(p) = &ec.path {
                export.path.clone_from(p);
            }
            if let Some(lf) = &ec.line_format {
                export.line_format.clone_from(lf);
            }
            self.exports.insert(name.clone(), export);
        }

        // [export] object
        #[allow(deprecated)] // for compatibility
        if let Some(ec) = &config.export {
            // an exporter without default export name is replaced by locations
            let (name, exporter) = ec
                .exporter
                .and_then(|exporter| Some((exporter.default_export_name()?, exporter)))
                .unwrap_or((LOCATIONS_EXPORT_NAME, Exporter::Locations));
            let export = self.get_or_create_auto_export(name, exporter);
            if let Some(b) = ec.auto {
                export.auto = b;
            }
            if let Some(p) = &ec.path {
                export.path.clone_from(p);
            }
            if let Some(lf) = &ec.line_format {
                export.line_format.clone_from(lf);
            }
        }

        #[allow(deprecated)] // for compatibility
        if let Some(b) = config.export_locations {
            self.get_or_create_auto_export(LOCATIONS_EXPORT_NAME, Exporter::Locations)
                .auto = b;
        }
    }
}

use crate::*;

#[test]
fn test_default_export_name_round_trip() {
    let exporters = [
        Exporter::Analyzer,
        Exporter::Analysis,
        Exporter::JsonReport,
        Exporter::Locations,
        Exporter::RawOutput,
    ];
    for exporter in exporters {
        if let Some(name) = exporter.default_export_name() {
            assert_eq!(Exporter::default_exporter_of_export(name), Some(exporter));
        }
    }
    assert_eq!(Exporter::Analyzer.default_export_name(), None);
    assert_eq!(Exporter::default_exporter_of_export("unknown"), None);
}

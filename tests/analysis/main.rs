//! Tests of the analyzers, from a command output to a report

use bacon::*;

mod nextest;
mod standard;

/// Builds the report of a command output given in its text form.
#[track_caller]
fn report(
    text: &str,
    analyzer: AnalyzerRef,
) -> Report {
    let output: RawCommandOutput = text.parse().unwrap();
    let mut analyzer = analyzer.create_analyzer();
    let mut command_output = CommandOutput::default();
    analyzer.receive_raw_output(&output, &mut command_output);
    analyzer.build_report().unwrap()
}

fn unstyled_lines(report: &Report) -> Vec<String> {
    report
        .lines
        .iter()
        .map(|line| line.content.to_unstyled())
        .collect()
}

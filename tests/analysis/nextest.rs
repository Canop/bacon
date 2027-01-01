use super::*;

#[test]
fn test_killed_tests_report() {
    let report = report(
        include_str!("nextest/killed_tests.txt"),
        AnalyzerRef::Nextest,
    );
    assert_eq!(report.stats.warnings, 1);
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 2);
    let mut failure_keys = report.failure_keys.clone();
    failure_keys.sort();
    assert_eq!(failure_keys, vec!["crash", "overflow"]);
    assert!(
        unstyled_lines(&report)
            .iter()
            .any(|line| line.contains("has overflowed its stack"))
    );
}

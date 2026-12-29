use crate::*;

fn report_with_error_code(
    line_types: &[LineType],
    error_code: i32,
) -> Report {
    let lines = line_types
        .iter()
        .enumerate()
        .map(|(idx, &line_type)| Line {
            item_idx: idx + 1,
            line_type,
            content: TLine::default(),
        })
        .collect();
    let mut report = Report::new(lines);
    report.error_code = Some(error_code);
    report
}

#[test]
fn test_unexplained_exit_code() {
    let warning = LineType::Title(Kind::Warning);
    assert!(report_with_error_code(&[], 101).has_unexplained_exit_code());
    assert!(report_with_error_code(&[warning], 101).has_unexplained_exit_code());
    assert!(!report_with_error_code(&[warning], 0).has_unexplained_exit_code());
    let error = LineType::Title(Kind::Error);
    assert!(!report_with_error_code(&[error, warning], 1).has_unexplained_exit_code());
    let test_fail = LineType::Title(Kind::TestFail);
    assert!(!report_with_error_code(&[test_fail], 101).has_unexplained_exit_code());
}

use super::*;

/// Builds the line from its text form.
#[track_caller]
fn tline(text: &str) -> TLine {
    let line: RawCommandOutputLine = text.parse().unwrap();
    CommandOutputLine::from(&line).content
}

#[test]
fn test_stdx_section_key_v1() {
    let analyzer = NextestLineAnalyzer::default();
    let content = tline(
        r"err \e[35;1m--- STDOUT:              bacon-test\e[0m \e[36mtests::\e[0m\e[34;1mfailing_test3\e[0m\e[35;1m ---\e[0m",
    );
    assert_eq!(
        analyzer.stdx_section_key_v1(&content),
        Some("tests::failing_test3".to_string())
    );
    let content = tline(
        r"err \e[31;1m--- STDERR:              bacon\e[0m \e[36manalysis::nextest_analyzer::\e[0m\e[34;1mtest_as_test_result\e[0m\e[31;1m ---\e[0m",
    );
    assert_eq!(
        analyzer.stdx_section_key_v1(&content),
        Some("analysis::nextest_analyzer::test_as_test_result".to_string())
    );
}

#[test]
fn test_canceling() {
    let content = tline(
        r"err \e[31;1m   Canceling\e[0m due to \e[31;1mtest failure\e[0m: \e[1m1\e[0m test still running",
    );
    assert_eq!(is_canceling(&content), true);
}

#[test]
fn test_as_test_result() {
    let content = tline(
        r"err \e[32;1m        PASS\e[0m [   0.003s] \e[35;1mbacon\e[0m \e[36manalysis::nextest_analyzer::test_canceling\e[0m",
    );
    assert_eq!(
        as_test_result(&content),
        Some((
            "analysis::nextest_analyzer::test_canceling".to_string(),
            true
        ))
    );
}

#[test]
fn test_as_test_result_killed() {
    let content = tline(
        r"err \e[31;1m     SIGABRT\e[0m [   0.006s] \e[35;1missue-bacon-477::bin/issue-bacon-477\e[0m \e[34;1mcrash\e[0m",
    );
    assert_eq!(as_test_result(&content), Some(("crash".to_string(), false)));
    let content = tline(
        r"err \e[31;1m     Summary\e[0m [   0.008s] \e[1m2\e[0m tests run: \e[1m0\e[0m \e[32;1mpassed\e[0m, \e[1m2\e[0m \e[31;1mfailed\e[0m, \e[1m0\e[0m \e[33;1mskipped\e[0m",
    );
    assert_eq!(as_test_result(&content), None);
    let content = tline(
        r"err \e[31;1m  Cancelling\e[0m due to \e[31;1mtest failure\e[0m: \e[1m1\e[0m test still running",
    );
    assert_eq!(as_test_result(&content), None);
}

#[test]
fn test_recognize_test_run_failed() {
    let content = tline(r"err \e[31;1merror\e[0m: test run failed");
    assert!(is_error_test_run_failed(&content));
}

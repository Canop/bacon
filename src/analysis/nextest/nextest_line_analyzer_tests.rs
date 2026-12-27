use super::*;

#[test]
fn test_stdx_section_key_v1() {
    let analyzer = NextestLineAnalyzer::default();
    let content = TLine {
        strings: vec![
            TString::new("\u{1b}[35;1m", "--- STDOUT:              bacon-test"),
            TString::new("", " "),
            TString::new("\u{1b}[36m", "tests::"),
            TString::new("\u{1b}[34;1m", "failing_test3"),
            TString::new("\u{1b}[35;1m", " ---"),
        ],
    };
    assert_eq!(
        analyzer.stdx_section_key_v1(&content),
        Some("tests::failing_test3".to_string())
    );
    let content = TLine {
        strings: vec![
            TString::new("\u{1b}[31;1m", "--- STDERR:              bacon"),
            TString::new("", " "),
            TString::new("\u{1b}[36m", "analysis::nextest_analyzer::"),
            TString::new("\u{1b}[34;1m", "test_as_test_result"),
            TString::new("\u{1b}[31;1m", " ---"),
        ],
    };
    assert_eq!(
        analyzer.stdx_section_key_v1(&content),
        Some("analysis::nextest_analyzer::test_as_test_result".to_string())
    );
}

#[test]
fn test_canceling() {
    let content = TLine {
        strings: vec![
            TString::new("\u{1b}[31;1m", "   Canceling"),
            TString::new("", " due to "),
            TString::new("\u{1b}[31;1m", "test failure"),
            TString::new("", ": "),
            TString::new("\u{1b}[1m", "1"),
            TString::new("", " test still running"),
        ],
    };
    assert_eq!(is_canceling(&content), true);
}

#[test]
fn test_as_test_result() {
    let content = TLine {
        strings: vec![
            TString::new("\u{1b}[32;1m", "        PASS"),
            TString::new("", " [   0.003s] "),
            TString::new("\u{1b}[35;1m", "bacon"),
            TString::new("", " "),
            TString::new("\u{1b}[36m", "analysis::nextest_analyzer::test_canceling"),
        ],
    };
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
    let content = TLine::from_tty(
        "\u{1b}[31;1m     SIGABRT\u{1b}[0m [   0.006s] \u{1b}[35;1missue-bacon-477::bin/issue-bacon-477\u{1b}[0m \u{1b}[34;1mcrash\u{1b}[0m",
    );
    assert_eq!(as_test_result(&content), Some(("crash".to_string(), false)));
    let content = TLine::from_tty(
        "\u{1b}[31;1m     Summary\u{1b}[0m [   0.008s] \u{1b}[1m2\u{1b}[0m tests run: \u{1b}[1m0\u{1b}[0m \u{1b}[32;1mpassed\u{1b}[0m, \u{1b}[1m2\u{1b}[0m \u{1b}[31;1mfailed\u{1b}[0m, \u{1b}[1m0\u{1b}[0m \u{1b}[33;1mskipped\u{1b}[0m",
    );
    assert_eq!(as_test_result(&content), None);
    let content = TLine::from_tty(
        "\u{1b}[31;1m  Cancelling\u{1b}[0m due to \u{1b}[31;1mtest failure\u{1b}[0m: \u{1b}[1m1\u{1b}[0m test still running",
    );
    assert_eq!(as_test_result(&content), None);
}

#[test]
fn test_killed_tests_report() {
    let output = [
        "\u{1b}[1m\u{1b}[33mwarning\u{1b}[0m\u{1b}[1m: function `unused` is never used\u{1b}[0m",
        "",
        "\u{1b}[1m\u{1b}[33mwarning\u{1b}[0m: `issue-bacon-477` (bin \"issue-bacon-477\" test) generated 1 warning",
        "\u{1b}[32;1m    Starting\u{1b}[0m \u{1b}[1m2\u{1b}[0m tests across \u{1b}[1m1\u{1b}[0m binary",
        "\u{1b}[31;1m     SIGABRT\u{1b}[0m [   0.006s] \u{1b}[35;1missue-bacon-477::bin/issue-bacon-477\u{1b}[0m \u{1b}[34;1mcrash\u{1b}[0m",
        "\u{1b}[31;1m  Cancelling\u{1b}[0m due to \u{1b}[31;1mtest failure\u{1b}[0m: \u{1b}[1m1\u{1b}[0m test still running",
        "\u{1b}[31;1m     SIGABRT\u{1b}[0m [   0.007s] \u{1b}[35;1missue-bacon-477::bin/issue-bacon-477\u{1b}[0m \u{1b}[34;1moverflow\u{1b}[0m",
        "\u{1b}[31;1m     Summary\u{1b}[0m [   0.008s] \u{1b}[1m2\u{1b}[0m tests run: \u{1b}[1m0\u{1b}[0m \u{1b}[32;1mpassed\u{1b}[0m, \u{1b}[1m2\u{1b}[0m \u{1b}[31;1mfailed\u{1b}[0m, \u{1b}[1m0\u{1b}[0m \u{1b}[33;1mskipped\u{1b}[0m",
        "\u{1b}[31;1m     SIGABRT\u{1b}[0m [   0.006s] \u{1b}[35;1missue-bacon-477::bin/issue-bacon-477\u{1b}[0m \u{1b}[34;1mcrash\u{1b}[0m",
        "\u{1b}[31;1m \u{1b}[0m \u{1b}[31;1mstdout\u{1b}[0m \u{1b}[31;1m\u{2500}\u{2500}\u{2500}\u{1b}[0m",
        "",
        "    running 1 test\u{1b}[0m",
        "",
        "    (test \u{1b}[31;1maborted\u{1b}[0m with signal \u{1b}[1m6\u{1b}[0m: SIGABRT)",
        "",
        "\u{1b}[31;1m     SIGABRT\u{1b}[0m [   0.007s] \u{1b}[35;1missue-bacon-477::bin/issue-bacon-477\u{1b}[0m \u{1b}[34;1moverflow\u{1b}[0m",
        "\u{1b}[31;1m \u{1b}[0m \u{1b}[31;1mstdout\u{1b}[0m \u{1b}[31;1m\u{2500}\u{2500}\u{2500}\u{1b}[0m",
        "",
        "    running 1 test\u{1b}[0m",
        "\u{1b}[31;1m \u{1b}[0m \u{1b}[31;1mstderr\u{1b}[0m \u{1b}[31;1m\u{2500}\u{2500}\u{2500}\u{1b}[0m",
        "",
        "    thread 'overflow' (31822049) has overflowed its stack",
        "    fatal runtime error: stack overflow, aborting\u{1b}[0m",
        "",
        "    (test \u{1b}[31;1maborted\u{1b}[0m with signal \u{1b}[1m6\u{1b}[0m: SIGABRT)",
        "",
        "\u{1b}[31;1merror\u{1b}[0m: test run failed",
    ];
    let lines: Vec<CommandOutputLine> = output
        .iter()
        .map(|tty| CommandOutputLine {
            content: TLine::from_tty(tty),
            origin: CommandStream::StdErr,
        })
        .collect();
    let report = crate::analysis::standard::build_report(&lines, NextestLineAnalyzer::default());
    assert_eq!(report.stats.warnings, 1);
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 2);
    let mut failure_keys = report.failure_keys.clone();
    failure_keys.sort();
    assert_eq!(failure_keys, vec!["crash", "overflow"]);
    assert!(
        report
            .lines
            .iter()
            .any(|line| line.content.to_raw().contains("has overflowed its stack"))
    );
}

#[test]
fn test_recognize_test_run_failed() {
    let content = TLine {
        strings: vec![
            TString::new("\u{1b}[31;1m", "error"),
            TString::new("", ": test run failed"),
        ],
    };
    assert!(is_error_test_run_failed(&content));
}

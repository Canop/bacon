use super::*;

fn err(content: &str) -> (CommandStream, &str) {
    (CommandStream::StdErr, content)
}

fn out(content: &str) -> (CommandStream, &str) {
    (CommandStream::StdOut, content)
}

fn report_of(output: &[(CommandStream, &str)]) -> Report {
    let lines: Vec<CommandOutputLine> = output
        .iter()
        .map(|(origin, tty)| CommandOutputLine {
            content: TLine::from_tty(tty),
            origin: *origin,
        })
        .collect();
    crate::analysis::standard::build_report(&lines, StandardLineAnalyzer::default())
}

fn raw_lines(report: &Report) -> Vec<String> {
    report
        .lines
        .iter()
        .map(|line| line.content.to_raw())
        .collect()
}

#[test]
fn test_as_stack_overflow_message() {
    assert_eq!(
        as_stack_overflow_message("thread 'tests::overflow' has overflowed its stack"),
        Some("tests::overflow"),
    );
    assert_eq!(
        as_stack_overflow_message("thread 'tests::overflow' (31634055) has overflowed its stack"),
        Some("tests::overflow"),
    );
    assert_eq!(
        as_stack_overflow_message("thread '<unknown>' (35471082) has overflowed its stack"),
        None,
    );
    assert_eq!(
        as_stack_overflow_message("thread 'main' (35471082) has overflowed its stack"),
        None,
    );
}

#[test]
fn test_crashed_test_binary_with_warning() {
    let report = report_of(&[
        err(
            "\u{1b}[1m\u{1b}[33mwarning\u{1b}[0m\u{1b}[1m: function `unused` is never used\u{1b}[0m",
        ),
        err(" \u{1b}[1m\u{1b}[94m--> \u{1b}[0msrc/main.rs:6:4"),
        err(""),
        err("\u{1b}[1m\u{1b}[33mwarning\u{1b}[0m: `r477` (bin \"r477\" test) generated 1 warning"),
        err(
            "\u{1b}[1m\u{1b}[92m    Finished\u{1b}[0m `test` profile [unoptimized + debuginfo] target(s) in 0.74s",
        ),
        err(
            "\u{1b}[1m\u{1b}[92m     Running\u{1b}[0m unittests src/main.rs (target/debug/deps/r477-345988a61218a244)",
        ),
        out(""),
        out("running 2 tests"),
        out("test ok ... ok"),
        err("\u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed, to rerun pass `--bin r477`"),
        err(""),
        err("Caused by:"),
        err(
            "  process didn't exit successfully: `target/debug/deps/r477-345988a61218a244` (signal: 6, SIGABRT: process abort signal)",
        ),
        err(
            "\u{1b}[1m\u{1b}[92m     Running\u{1b}[0m tests/it.rs (target/debug/deps/it-f5a636796dfb24bf)",
        ),
        out(""),
        out("running 0 tests"),
        out(""),
        out(
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s",
        ),
        out(""),
        err("\u{1b}[1m\u{1b}[91merror\u{1b}[0m: 1 target failed:"),
        err("    `--bin r477`"),
    ]);
    assert_eq!(report.stats.warnings, 1);
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 1);
    assert!(report.has_unattributed_failure);
    assert!(report.failure_keys.is_empty());
    assert!(!report.can_scope_tests());
    let fail_lines: Vec<String> = report
        .lines
        .iter()
        .filter(|line| line.item_idx == 1)
        .map(|line| line.content.to_raw())
        .collect();
    assert_eq!(
        fail_lines,
        vec![
            "process didn't exit successfully: `target/debug/deps/r477-345988a61218a244` (signal: 6, SIGABRT: process abort signal)",
        ],
    );
}

#[test]
fn test_failed_build_script_is_not_a_test_failure() {
    let report = report_of(&[
        err(
            "\u{1b}[1m\u{1b}[91merror\u{1b}[0m: failed to run custom build command for `bs v0.1.0 (/x/bs)`",
        ),
        err(""),
        err("Caused by:"),
        err(
            "  process didn't exit successfully: `/x/bs/target/debug/build/bs/90a51aac17d7ff48/out/build_script_build` (exit status: 1)",
        ),
    ]);
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 0);
    assert!(!report.has_unattributed_failure);
}

#[test]
fn test_stack_overflow_counted_once() {
    let report = report_of(&[
        out(""),
        out("running 1 test"),
        err(""),
        err("thread 'overflow' (31634055) has overflowed its stack"),
        err("fatal runtime error: stack overflow, aborting"),
        err(
            "\u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed, to rerun pass `--bin issue-bacon-477`",
        ),
        err(""),
        err("Caused by:"),
        err(
            "  process didn't exit successfully: `target/debug/deps/issue_bacon_477-6e072a260d5b6e05 overflow` (signal: 6, SIGABRT: process abort signal)",
        ),
    ]);
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 1);
    assert_eq!(report.failure_keys, vec!["overflow"]);
    assert!(!report.has_unattributed_failure);
    assert_eq!(
        raw_lines(&report),
        vec![
            "failed: overflow",
            "fatal runtime error: stack overflow, aborting",
            "",
            "Caused by:",
            "  process didn't exit successfully: `target/debug/deps/issue_bacon_477-6e072a260d5b6e05 overflow` (signal: 6, SIGABRT: process abort signal)",
        ],
    );
}

#[test]
fn test_stack_overflow_of_a_non_test_thread() {
    let report = report_of(&[
        out(""),
        out("running 1 test"),
        err("thread '<unknown>' (35471082) has overflowed its stack"),
        err("fatal runtime error: stack overflow, aborting"),
        err(
            "\u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed, to rerun pass `--bin issue-bacon-477`",
        ),
        err(""),
        err("Caused by:"),
        err(
            "  process didn't exit successfully: `target/debug/deps/issue_bacon_477-6e072a260d5b6e05 spawned_overflow` (signal: 6, SIGABRT: process abort signal)",
        ),
    ]);
    assert_eq!(report.stats.test_fails, 1);
    assert!(report.failure_keys.is_empty());
    assert!(report.has_unattributed_failure);
}

#[test]
fn test_unstyled_crashes_in_two_test_binaries() {
    let report = report_of(&[
        err("     Running unittests src/main.rs (target/debug/deps/r477-345988a61218a244)"),
        out(""),
        out("running 1 test"),
        err("thread 'overflow' (31634055) has overflowed its stack"),
        err("fatal runtime error: stack overflow, aborting"),
        err("error: test failed, to rerun pass `--bin r477`"),
        err(""),
        err("Caused by:"),
        err(
            "  process didn't exit successfully: `target/debug/deps/r477-345988a61218a244` (signal: 6, SIGABRT: process abort signal)",
        ),
        err("     Running tests/it.rs (target/debug/deps/it-f5a636796dfb24bf)"),
        out(""),
        out("running 1 test"),
        err("error: test failed, to rerun pass `--test it`"),
        err(""),
        err("Caused by:"),
        err(
            "  process didn't exit successfully: `target/debug/deps/it-f5a636796dfb24bf` (signal: 6, SIGABRT: process abort signal)",
        ),
    ]);
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 2);
    assert_eq!(report.failure_keys, vec!["overflow"]);
    assert!(report.has_unattributed_failure);
}

#[test]
fn test_ordinary_test_failure_has_no_error() {
    let report = report_of(&[
        err(
            "\u{1b}[1m\u{1b}[92m     Running\u{1b}[0m tests/it.rs (target/debug/deps/it-f5a636796dfb24bf)",
        ),
        out(""),
        out("running 1 test"),
        out("test it_fail ... FAILED"),
        out(""),
        out("failures:"),
        out(""),
        out("---- it_fail stdout ----"),
        out(""),
        out("thread 'it_fail' (31634100) panicked at tests/it.rs:4:16:"),
        out("assertion `left == right` failed"),
        out(""),
        out("failures:"),
        out("    it_fail"),
        out(""),
        out(
            "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
        ),
        out(""),
        err("\u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed, to rerun pass `--test it`"),
    ]);
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 1);
    assert!(!report.has_unattributed_failure);
}

#[test]
fn test_cargo_test_end_amid_test_output() {
    let report = report_of(&[
        out("running 1 test"),
        out("test it_fail ... FAILED"),
        out(""),
        out("failures:"),
        out(""),
        out("---- it_fail stdout ----"),
        out("thread 'it_fail' (31634100) panicked at tests/it.rs:4:16:"),
        err("\u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed, to rerun pass `--test it`"),
        out("assertion `left == right` failed"),
    ]);
    assert_eq!(report.stats.test_fails, 1);
    assert_eq!(
        raw_lines(&report),
        vec![
            "failed: it_fail",
            "thread 'it_fail' (31634100) panicked at tests/it.rs:4:16:",
            "assertion `left == right` failed",
        ],
    );
}

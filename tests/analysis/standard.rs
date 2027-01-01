use super::*;

fn standard_report(text: &str) -> Report {
    report(text, AnalyzerRef::Standard)
}

#[test]
fn test_crashed_test_binary_with_warning() {
    let report = standard_report(include_str!(
        "standard/crashed_test_binary_with_warning.txt"
    ));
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
        .map(|line| line.content.to_unstyled())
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
    let report = standard_report(
        r"
        err \e[1m\e[91merror\e[0m: failed to run custom build command for `bs v0.1.0 (/x/bs)`
        err
        err Caused by:
        err   process didn't exit successfully: `/x/bs/target/debug/build/bs/90a51aac17d7ff48/out/build_script_build` (exit status: 1)
        ",
    );
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 0);
    assert!(!report.has_unattributed_failure);
}

#[test]
fn test_stack_overflow_counted_once() {
    let report = standard_report(
        r"
        out
        out running 1 test
        err
        err thread 'overflow' (31634055) has overflowed its stack
        err fatal runtime error: stack overflow, aborting
        err \e[1m\e[91merror\e[0m: test failed, to rerun pass `--bin issue-bacon-477`
        err
        err Caused by:
        err   process didn't exit successfully: `target/debug/deps/issue_bacon_477-6e072a260d5b6e05 overflow` (signal: 6, SIGABRT: process abort signal)
        ",
    );
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 1);
    assert_eq!(report.failure_keys, vec!["overflow"]);
    assert!(!report.has_unattributed_failure);
    assert_eq!(
        unstyled_lines(&report),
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
    let report = standard_report(
        r"
        out
        out running 1 test
        err thread '<unknown>' (35471082) has overflowed its stack
        err fatal runtime error: stack overflow, aborting
        err \e[1m\e[91merror\e[0m: test failed, to rerun pass `--bin issue-bacon-477`
        err
        err Caused by:
        err   process didn't exit successfully: `target/debug/deps/issue_bacon_477-6e072a260d5b6e05 spawned_overflow` (signal: 6, SIGABRT: process abort signal)
        ",
    );
    assert_eq!(report.stats.test_fails, 1);
    assert!(report.failure_keys.is_empty());
    assert!(report.has_unattributed_failure);
}

#[test]
fn test_unstyled_crashes_in_two_test_binaries() {
    let report = standard_report(include_str!(
        "standard/unstyled_crashes_in_two_test_binaries.txt"
    ));
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 2);
    assert_eq!(report.failure_keys, vec!["overflow"]);
    assert!(report.has_unattributed_failure);
}

#[test]
fn test_ordinary_test_failure_has_no_error() {
    let report = standard_report(include_str!("standard/ordinary_test_failure.txt"));
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 1);
    assert!(!report.has_unattributed_failure);
}

#[test]
fn test_cargo_test_end_amid_test_output() {
    let report = standard_report(
        r"
        out running 1 test
        out test it_fail ... FAILED
        out
        out failures:
        out
        out ---- it_fail stdout ----
        out thread 'it_fail' (31634100) panicked at tests/it.rs:4:16:
        err \e[1m\e[91merror\e[0m: test failed, to rerun pass `--test it`
        out assertion `left == right` failed
        ",
    );
    assert_eq!(report.stats.test_fails, 1);
    assert_eq!(
        unstyled_lines(&report),
        vec![
            "failed: it_fail",
            "thread 'it_fail' (31634100) panicked at tests/it.rs:4:16:",
            "assertion `left == right` failed",
        ],
    );
}

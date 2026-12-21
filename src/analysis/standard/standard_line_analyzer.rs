use {
    crate::*,
    lazy_regex::*,
};

#[cfg(not(windows))]
const CSI_ERROR_BODY: &str = CSI_BOLD;
#[cfg(windows)]
const CSI_ERROR_BODY: &str = CSI_BOLD_WHITE;

#[derive(Debug, Default)]
pub struct StandardLineAnalyzer;

impl LineAnalyzer for StandardLineAnalyzer {
    fn analyze_line(
        &mut self,
        cmd_line: &CommandOutputLine,
    ) -> LineAnalysis {
        analyze_line(cmd_line)
    }
}

fn analyze_line(cmd_line: &CommandOutputLine) -> LineAnalysis {
    let content = &cmd_line.content;
    let mut key = None;
    let line_type = if cmd_line.content.is_blank() {
        LineType::Normal
    } else if let Some(content) = cmd_line.content.if_unstyled() {
        if let Some((k, r)) = as_test_result(content) {
            key = Some(k.to_string());
            LineType::TestResult(r)
        } else if let Some(k) = as_test_stdout_title(content) {
            key = Some(k.to_string());
            LineType::Title(Kind::TestOutput)
        } else if let Some(k) = as_stack_overflow_message(content) {
            key = Some(k.to_string());
            LineType::Title(Kind::TestFail)
        } else if cmd_line.origin == CommandStream::StdErr
            && regex_is_match!(r"^\s+process didn't exit successfully: ", content)
        {
            // cargo's explanation when a test binary is killed (eg abort, stack overflow)
            // or exits with an unexpected code
            LineType::Title(Kind::Error)
        } else if cmd_line.origin == CommandStream::StdErr
            && regex_is_match!("^error: ", content)
            && !regex_is_match!("^error: aborting due to", content)
        {
            // This recognizes the error in case there's no styling (eg miri run, see issue #251).
            // If there proves to be too many false positives, this might be moved to an "unstyled"
            // analyzer dedicated to those cases when we can't get any styling information.
            LineType::Title(Kind::Error)
        } else if cmd_line.origin == CommandStream::StdErr
            && regex_is_match!("^warning: ", content)
            && !regex_is_match!(r"generated \d+ warnings?$", content)
        {
            // This recognizes the warning in case there's no styling (eg miri run, see issue #251)
            LineType::Title(Kind::Warning)
        } else if regex_is_match!("^failures:$", content) {
            // this isn't very discriminant...
            LineType::Title(Kind::Sum)
        } else if regex_is_match!("[Rr]un with (`)?RUST_BACKTRACE=", content) {
            LineType::BacktraceSuggestion
        } else if regex_is_match!(r#", [^:\s'"]+:\d+:\d+$"#, content) {
            // this kind of location comes up in test failures
            LineType::Location
        } else if regex_is_match!(r#"^\s+--> [^:\s'"]+:\d+:\d+$"#, content) {
            // this comes up in test failures to compile
            LineType::Location
        } else if regex_is_match!(
            r#"^thread '.+'( \(\d+\))? panicked at [^:\s'"]+:\d+:\d+:$"#,
            content
        ) {
            // this comes up in test failures
            LineType::Location
        } else {
            LineType::Normal
        }
    } else {
        let ts0 = content.strings.get(0);
        let ts1 = content.strings.get(1);
        match (ts0, ts1) {
            (Some(title), Some(body)) => {
                match (
                    title.csi.as_ref(),
                    title.raw.as_ref(),
                    body.csi.as_ref(),
                    body.raw.as_ref(),
                ) {
                    (CSI_BOLD_RED | CSI_BOLD_4BIT_RED, "error", CSI_ERROR_BODY, body_raw)
                        if body_raw.starts_with(": aborting due to") =>
                    {
                        LineType::Title(Kind::Sum)
                    }
                    (CSI_BOLD_RED | CSI_BOLD_4BIT_RED, title_raw, CSI_ERROR_BODY, _)
                        if title_raw.starts_with("error") =>
                    {
                        LineType::Title(Kind::Error)
                    }
                    #[cfg(not(windows))]
                    (CSI_BOLD_YELLOW, "warning", _, body_raw) => {
                        determine_warning_type(body_raw, content)
                    }
                    #[cfg(windows)]
                    (CSI_BOLD_YELLOW | CSI_BOLD_4BIT_YELLOW, "warning", _, body_raw) => {
                        determine_warning_type(body_raw, content)
                    }
                    (title_csi, title_raw, "", _)
                        if !title_csi.is_empty()
                            && matches!(title_raw.trim_start(), "Running" | "Doc-tests") =>
                    {
                        // cargo starting the next test binary
                        LineType::SectionEnd
                    }
                    ("", title_raw, CSI_BOLD_BLUE | CSI_BOLD_4BIT_BLUE, "--> ")
                        if is_spaces(title_raw) =>
                    {
                        LineType::Location
                    }
                    ("", title_raw, CSI_BOLD_BLUE | CSI_BOLD_4BIT_BLUE, "::: ")
                        if is_spaces(title_raw) =>
                    {
                        LineType::Location
                    }
                    ("", k, CSI_BOLD_RED | CSI_RED, "FAILED") if content.strings.len() == 2 => {
                        if let Some(k) = as_test_name(k) {
                            key = Some(k.to_string());
                            LineType::TestResult(false)
                        } else {
                            LineType::Normal
                        }
                    }
                    ("", k, CSI_GREEN, "ok") => {
                        if let Some(k) = as_test_name(k) {
                            key = Some(k.to_string());
                            LineType::TestResult(true)
                        } else {
                            LineType::Normal
                        }
                    }
                    _ => LineType::Normal,
                }
            }
            (Some(content), None) => {
                if regex_is_match!(
                    r#"^\s*thread '.+'( \(\d+\))? panicked at [^:\s'"]+:\d+:\d+:$"#,
                    &content.raw
                ) {
                    // this comes up in nextest failures
                    LineType::Location
                } else {
                    LineType::Normal
                }
            }
            _ => LineType::Normal, // empty line
        }
    };
    LineAnalysis { line_type, key }
}

fn determine_warning_type(
    body_raw: &str,
    content: &TLine,
) -> LineType {
    if is_n_warnings_emitted(body_raw)
        || is_generated_n_warnings(&content.strings)
        || is_build_failed(content.strings.get(2))
    {
        LineType::Title(Kind::Sum)
    } else {
        LineType::Title(Kind::Warning)
    }
}

fn is_spaces(s: &str) -> bool {
    s.chars().all(|c| c.is_ascii_whitespace())
}

/// check if the string starts with something like ": 15 warnings emitted"
fn is_n_warnings_emitted(s: &str) -> bool {
    regex_is_match!(r#"^: \d+ warnings? emitted"#, s)
}
fn is_generated_n_warnings(ts: &[TString]) -> bool {
    ts.iter()
        .any(|ts| regex_is_match!(r#"generated \d+ warnings?"#, &ts.raw))
}
fn is_build_failed(ts: Option<&TString>) -> bool {
    ts.is_some_and(|ts| regex_is_match!(r#"^\s*build failed"#, &ts.raw))
}

/// similar to `as_test_result` but without the FAILED|ok part
/// This is used in case of styled output (because the FAILED|ok
/// part is in another `TString`)
fn as_test_name(s: &str) -> Option<&str> {
    regex_captures!(
        r#"^(?:test\s+)?(.+?)(?: - should panic\s*)?(?: - compile\s*)?\s+...\s*$"#,
        s
    )
    .map(|(_, key)| key)
}

/// return Some when the line is the non detailed
/// result of a test, for example
///
///  `"test str_fit::fitting_count_tests::test_count_fitting ... FAILED"`
/// or
///  `"test wrap::wrap_tests::check_space_removing ... ok"`
/// or
///  `"test src/lib.rs - (line 6) ... FAILED"`
/// or
///  `"test src/lib.rs - (line 10) ... ok"`
/// or
///  `"test src/mode.rs - mode::Mode::new (line 121) - compile ... FAILED"`
/// (in this case, the " - compile" part isn't in the key, see #64)
/// or
///  `"test tests::another - should panic ... FAILED"`
/// (in this case, the " - should panic" part isn't in the key, see #95)
fn as_test_result(s: &str) -> Option<(&str, bool)> {
    regex_captures!(
        r#"^\s*(?:test\s+)?(.+?)(?: - should panic\s*)?(?: - compile\s*)?\s+...\s+(\w+)$"#,
        s
    )
    .and_then(|(_, key, outcome)| match outcome {
        "ok" => Some((key, true)),
        "FAILED" => Some((key, false)),
        other => {
            warn!("unrecognized doctest outcome: {other:?}");
            None
        }
    })
}

/// return Some(key) when the line is like this:
/// "---- key stdout ----"
fn as_test_stdout_title(s: &str) -> Option<&str> {
    regex_captures!(r#"^---- (.+) stdout ----$"#, s).map(|(_, key)| key)
}

/// Returns Some(key) when the line is like either
/// - `thread 'key' has overflowed its stack`
/// - `thread 'key' (12345) has overflowed its stack`
fn as_stack_overflow_message(s: &str) -> Option<&str> {
    regex_captures!(r"^thread '(.+)'(?: \(\d+\))? has overflowed its stack$", s).map(|(_, key)| key)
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
}

#[cfg(test)]
fn report_of(output: &[(CommandStream, &str)]) -> Report {
    let lines: Vec<CommandOutputLine> = output
        .iter()
        .map(|(origin, tty)| CommandOutputLine {
            content: TLine::from_tty(tty),
            origin: *origin,
        })
        .collect();
    super::build_report(&lines, StandardLineAnalyzer)
}

#[test]
fn test_crashed_test_binary_with_warning() {
    use CommandStream::*;
    let report = report_of(&[
        (
            StdErr,
            "\u{1b}[1m\u{1b}[33mwarning\u{1b}[0m\u{1b}[1m: function `unused` is never used\u{1b}[0m",
        ),
        (StdErr, " \u{1b}[1m\u{1b}[94m--> \u{1b}[0msrc/main.rs:6:4"),
        (StdErr, ""),
        (
            StdErr,
            "\u{1b}[1m\u{1b}[33mwarning\u{1b}[0m: `r477` (bin \"r477\" test) generated 1 warning",
        ),
        (
            StdErr,
            "\u{1b}[1m\u{1b}[92m    Finished\u{1b}[0m `test` profile [unoptimized + debuginfo] target(s) in 0.74s",
        ),
        (
            StdErr,
            "\u{1b}[1m\u{1b}[92m     Running\u{1b}[0m unittests src/main.rs (target/debug/deps/r477-345988a61218a244)",
        ),
        (StdOut, ""),
        (StdOut, "running 1 test"),
        (
            StdErr,
            "\u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed, to rerun pass `--bin r477`",
        ),
        (StdErr, ""),
        (StdErr, "Caused by:"),
        (
            StdErr,
            "  process didn't exit successfully: `target/debug/deps/r477-345988a61218a244` (signal: 6, SIGABRT: process abort signal)",
        ),
        (
            StdErr,
            "\u{1b}[1m\u{1b}[92m     Running\u{1b}[0m tests/it.rs (target/debug/deps/it-f5a636796dfb24bf)",
        ),
        (StdOut, ""),
        (StdOut, "running 0 tests"),
        (StdOut, ""),
        (
            StdOut,
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s",
        ),
        (StdOut, ""),
        (
            StdErr,
            "\u{1b}[1m\u{1b}[91merror\u{1b}[0m: 1 target failed:",
        ),
        (StdErr, "    `--bin r477`"),
    ]);
    assert_eq!(report.stats.warnings, 1);
    assert_eq!(report.stats.errors, 1);
    let error_lines: Vec<String> = report
        .lines
        .iter()
        .filter(|line| line.item_idx == 1)
        .map(|line| line.content.to_raw())
        .collect();
    assert_eq!(
        error_lines,
        vec![
            "  process didn't exit successfully: `target/debug/deps/r477-345988a61218a244` (signal: 6, SIGABRT: process abort signal)"
        ],
    );
}

#[test]
fn test_ordinary_test_failure_has_no_error() {
    use CommandStream::*;
    let report = report_of(&[
        (
            StdErr,
            "\u{1b}[1m\u{1b}[92m     Running\u{1b}[0m tests/it.rs (target/debug/deps/it-f5a636796dfb24bf)",
        ),
        (StdOut, ""),
        (StdOut, "running 1 test"),
        (StdOut, "test it_fail ... FAILED"),
        (StdOut, ""),
        (StdOut, "failures:"),
        (StdOut, ""),
        (StdOut, "---- it_fail stdout ----"),
        (StdOut, ""),
        (
            StdOut,
            "thread 'it_fail' (31634100) panicked at tests/it.rs:4:16:",
        ),
        (StdOut, "assertion `left == right` failed"),
        (StdOut, ""),
        (StdOut, "failures:"),
        (StdOut, "    it_fail"),
        (StdOut, ""),
        (
            StdOut,
            "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s",
        ),
        (StdOut, ""),
        (
            StdErr,
            "\u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed, to rerun pass `--test it`",
        ),
    ]);
    assert_eq!(report.stats.errors, 0);
    assert_eq!(report.stats.test_fails, 1);
}

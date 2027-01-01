use {
    super::test_binary_state::TestBinaryState,
    crate::*,
    lazy_regex::*,
};

#[cfg(not(windows))]
const CSI_ERROR_BODY: &str = CSI_BOLD;
#[cfg(windows)]
const CSI_ERROR_BODY: &str = CSI_BOLD_WHITE;

#[derive(Debug, Default)]
pub struct StandardLineAnalyzer {
    // state related to the analysis of the current test output
    test_binary: TestBinaryState,
}

impl LineAnalyzer for StandardLineAnalyzer {
    fn analyze_line(
        &mut self,
        cmd_line: &CommandOutputLine,
    ) -> LineAnalysis {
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
                self.test_binary.on_test_crash()
            } else if cmd_line.origin == CommandStream::StdErr
                && regex_is_match!(r"^\s+process didn't exit successfully: ", content)
            {
                // cargo's explanation when a binary is killed (eg abort, stack overflow)
                // or exits with an unexpected code
                self.test_binary.on_process_end()
            } else if cmd_line.origin == CommandStream::StdErr
                && regex_is_match!(r"^\s+(?:Running|Doc-tests) ", content)
            {
                // cargo starting the next test binary
                self.test_binary.on_start()
            } else if cmd_line.origin == CommandStream::StdErr
                && content
                    .strip_prefix("error")
                    .is_some_and(is_cargo_test_failed)
            {
                self.test_binary.on_cargo_test_failed()
            } else if cmd_line.origin == CommandStream::StdErr
                && content
                    .strip_prefix("error")
                    .is_some_and(is_cargo_targets_failed)
            {
                LineType::Title(Kind::Sum)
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
                        title.unstyled.as_ref(),
                        body.csi.as_ref(),
                        body.unstyled.as_ref(),
                    ) {
                        (CSI_BOLD_RED | CSI_BOLD_4BIT_RED, "error", CSI_ERROR_BODY, body_text)
                            if body_text.starts_with(": aborting due to") =>
                        {
                            LineType::Title(Kind::Sum)
                        }
                        (CSI_BOLD_RED | CSI_BOLD_4BIT_RED, "error", "", body_text)
                            if is_cargo_test_failed(body_text) =>
                        {
                            self.test_binary.on_cargo_test_failed()
                        }
                        (CSI_BOLD_RED | CSI_BOLD_4BIT_RED, "error", "", body_text)
                            if is_cargo_targets_failed(body_text) =>
                        {
                            LineType::Title(Kind::Sum)
                        }
                        (CSI_BOLD_RED | CSI_BOLD_4BIT_RED, title_text, CSI_ERROR_BODY, _)
                            if title_text.starts_with("error") =>
                        {
                            LineType::Title(Kind::Error)
                        }
                        #[cfg(not(windows))]
                        (CSI_BOLD_YELLOW, "warning", _, body_text) => {
                            determine_warning_type(body_text, content)
                        }
                        #[cfg(windows)]
                        (CSI_BOLD_YELLOW | CSI_BOLD_4BIT_YELLOW, "warning", _, body_text) => {
                            determine_warning_type(body_text, content)
                        }
                        (title_csi, title_text, "", _)
                            if !title_csi.is_empty()
                                && matches!(title_text.trim_start(), "Running" | "Doc-tests") =>
                        {
                            // cargo starting the next test binary
                            self.test_binary.on_start()
                        }
                        ("", title_text, CSI_BOLD_BLUE | CSI_BOLD_4BIT_BLUE, "--> ")
                            if is_spaces(title_text) =>
                        {
                            LineType::Location
                        }
                        ("", title_text, CSI_BOLD_BLUE | CSI_BOLD_4BIT_BLUE, "::: ")
                            if is_spaces(title_text) =>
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
                        &content.unstyled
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
}

fn determine_warning_type(
    body_text: &str,
    content: &TLine,
) -> LineType {
    if is_n_warnings_emitted(body_text)
        || is_generated_n_warnings(&content.strings)
        || is_build_failed(content.strings.get(2))
    {
        LineType::Title(Kind::Sum)
    } else {
        LineType::Title(Kind::Warning)
    }
}

/// check if the string, following an "error" title, is like
/// ": test failed, to rerun pass `--lib`"
fn is_cargo_test_failed(s: &str) -> bool {
    regex_is_match!(r"^: (?:doc)?test failed, to rerun", s)
}

/// check if the string, following an "error" title, is like ": 2 targets failed:"
fn is_cargo_targets_failed(s: &str) -> bool {
    regex_is_match!(r"^: [0-9]+ targets? failed:", s)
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
        .any(|ts| regex_is_match!(r#"generated \d+ warnings?"#, &ts.unstyled))
}
fn is_build_failed(ts: Option<&TString>) -> bool {
    ts.is_some_and(|ts| regex_is_match!(r#"^\s*build failed"#, &ts.unstyled))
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
///
/// and the thread is a test, not `main` or `<unknown>`
fn as_stack_overflow_message(s: &str) -> Option<&str> {
    regex_captures!(
        r"^thread '(.+)'(?: \([0-9]+\))? has overflowed its stack$",
        s
    )
    .map(|(_, key)| key)
    .filter(|key| !key.starts_with('<') && *key != "main")
}

#[cfg(test)]
#[path = "standard_line_analyzer_tests.rs"]
mod tests;

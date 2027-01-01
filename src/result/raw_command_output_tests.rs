use {
    super::raw_command_output_line_tests::{
        err,
        out,
    },
    crate::*,
};

#[test]
fn test_written_text_round_trip() {
    let output = RawCommandOutput {
        lines: vec![
            out("running 1 test\n"),
            err("\u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed\n"),
            err("\n"),
            err("  process didn't exit: `C:\\x\\y.exe`\n"),
            out("a\tb\r\n"),
            err("\u{1b}[1mbell\u{7}\u{1b}[0m and final space \n"),
        ],
    };
    let text = concat!(
        "OUT running 1 test\n",
        "ERR \u{1b}[1m\u{1b}[91merror\u{1b}[0m: test failed\n",
        "ERR\n",
        "ERR   process didn't exit: `C:\\x\\y.exe`\n",
        "out a\\tb\\r\n",
        "err \\e[1mbell\\x07\\e[0m and final space\\x20\n",
    );
    assert_eq!(output.to_string(), text);
    assert_eq!(text.parse(), Ok(output));
}

#[test]
fn test_escaped_lines_are_unescaped() {
    let text = "out a\\tb\\r\\x07\\\\c\nerr \\e[1merror\\e[0m\\x20\nerr\n";
    let output: RawCommandOutput = text.parse().unwrap();
    assert_eq!(
        output.lines,
        vec![
            out("a\tb\r\u{7}\\c\n"),
            err("\u{1b}[1merror\u{1b}[0m \n"),
            err("\n"),
        ],
    );
}

#[test]
fn test_literal_lines_are_read_as_they_are() {
    let text = "OUT running 1 test\nERR \u{1b}[1merror\u{1b}[0m: no \\e escape in a\\b\nERR\n";
    let output: RawCommandOutput = text.parse().unwrap();
    assert_eq!(
        output.lines,
        vec![
            out("running 1 test\n"),
            err("\u{1b}[1merror\u{1b}[0m: no \\e escape in a\\b\n"),
            err("\n"),
        ],
    );
}

#[test]
fn test_indented_text_with_blank_lines() {
    let output: RawCommandOutput = r"
        out running 1 test
        err \e[1merror\e[0m: test failed

        err   indented content
    "
    .parse()
    .unwrap();
    assert_eq!(
        output.lines,
        vec![
            out("running 1 test\n"),
            err("\u{1b}[1merror\u{1b}[0m: test failed\n"),
            err("  indented content\n"),
        ],
    );
}

#[test]
fn test_invalid_line_is_numbered() {
    assert_eq!(
        "out ok\n\nerr bad \\z\n".parse::<RawCommandOutput>(),
        Err(ParseRawOutputError {
            line_number: 3,
            error: ParseRawLineError::InvalidEscape,
        }),
    );
}

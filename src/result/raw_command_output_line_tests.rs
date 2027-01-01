use crate::*;

pub(super) fn out(content: &str) -> RawCommandOutputLine {
    RawCommandOutputLine {
        content: content.to_string(),
        origin: CommandStream::StdOut,
    }
}

pub(super) fn err(content: &str) -> RawCommandOutputLine {
    RawCommandOutputLine {
        content: content.to_string(),
        origin: CommandStream::StdErr,
    }
}

fn line_error(text: &str) -> Option<ParseRawLineError> {
    text.parse::<RawCommandOutputLine>().err()
}

#[test]
fn test_each_tag_gives_its_origin_and_form() {
    assert_eq!("OUT a\\tb".parse(), Ok(out("a\\tb\n")));
    assert_eq!("ERR a\\tb".parse(), Ok(err("a\\tb\n")));
    assert_eq!("out a\\tb".parse(), Ok(out("a\tb\n")));
    assert_eq!("err a\\tb".parse(), Ok(err("a\tb\n")));
}

#[test]
fn test_line_without_end_of_line_is_written_the_same() {
    assert_eq!(out("unterminated").to_string(), "OUT unterminated");
    assert_eq!(out("terminated\n").to_string(), "OUT terminated");
}

#[test]
fn test_final_whitespace_is_escaped() {
    let cases = [
        ("a b \n", "out a b\\x20"),
        ("a\tb\t\n", "out a\\tb\\t"),
        ("a\r\n", "out a\\r"),
        ("a\u{c}\n", "out a\\x0c"),
        ("a\u{a0}b\u{a0}\n", "out a\u{a0}b\\xa0"),
        ("a\u{3000}b\u{3000}\n", "out a\u{3000}b\\u{3000}"),
        (" \n", "out \\x20"),
        (" a\tb\n", "OUT  a\tb"),
    ];
    for (content, text) in cases {
        assert_eq!(out(content).to_string(), text);
        assert_eq!(text.parse(), Ok(out(content)));
    }
}

#[test]
fn test_invalid_lines() {
    let no_tag = ParseRawLineError::NoTag;
    assert_eq!(line_error("running 1 test"), Some(no_tag));
    assert_eq!(line_error("OUTPUT"), Some(no_tag));
    let invalid_escape = ParseRawLineError::InvalidEscape;
    assert_eq!(line_error("err a\\qb"), Some(invalid_escape));
    assert_eq!(line_error("err a\\x4"), Some(invalid_escape));
    assert_eq!(line_error("err a\\"), Some(invalid_escape));
    assert_eq!(line_error("err a\\nb"), Some(invalid_escape));
    assert_eq!(line_error("err a\\x0ab"), Some(invalid_escape));
    assert_eq!(line_error("err a\\u{a}b"), Some(invalid_escape));
    assert_eq!(line_error("err a\\u3000"), Some(invalid_escape));
    assert_eq!(line_error("err a\\u{3000"), Some(invalid_escape));
    assert_eq!(line_error("err a\\u{d800}"), Some(invalid_escape));
    assert_eq!(line_error("ERR a\\qb"), None);
}

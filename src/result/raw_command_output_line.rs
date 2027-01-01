use {
    crate::*,
    serde::{
        Deserialize,
        Serialize,
    },
    std::{
        fmt::{
            self,
            Write,
        },
        str::FromStr,
    },
};

/// a line coming either from stdout or from stderr, before TTY parsing
///
/// Its text form is a tag telling the origin, then a space and the
/// content, without its end of line. The content is either literal,
/// after an `OUT` or `ERR` tag, or escaped, after an `out` or `err` tag.
///
/// By contract, the content has no `\n` other than a final one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RawCommandOutputLine {
    pub content: String,
    pub origin: CommandStream,
}

/// How the content of a line is written in the text form
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContentForm {
    /// as received from the command
    Literal,
    /// with `\e`, `\t`, `\r`, `\\`, `\xHH` and `\u{H…}` sequences
    Escaped,
}

const OUT_LITERAL: &str = "OUT";
const ERR_LITERAL: &str = "ERR";
const OUT_ESCAPED: &str = "out";
const ERR_ESCAPED: &str = "err";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseRawLineError {
    /// the line doesn't start with `OUT`, `ERR`, `out` or `err`
    NoTag,
    /// a `\` of an escaped content isn't followed by a known escape
    InvalidEscape,
}

impl ContentForm {
    fn tag(
        self,
        origin: CommandStream,
    ) -> &'static str {
        match (self, origin) {
            (Self::Literal, CommandStream::StdOut) => OUT_LITERAL,
            (Self::Literal, CommandStream::StdErr) => ERR_LITERAL,
            (Self::Escaped, CommandStream::StdOut) => OUT_ESCAPED,
            (Self::Escaped, CommandStream::StdErr) => ERR_ESCAPED,
        }
    }
}

/// Writes the line in the literal form, or in the escaped one when the
/// literal one would lose more than the absence of an end of line.
impl fmt::Display for RawCommandOutputLine {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let content = self.content.trim_end_matches('\n');
        // editors remove the final whitespace, and reading removes a final `\r`
        let form = if content.ends_with(char::is_whitespace) {
            ContentForm::Escaped
        } else {
            ContentForm::Literal
        };
        f.write_str(form.tag(self.origin))?;
        if content.is_empty() {
            return Ok(());
        }
        f.write_char(' ')?;
        match form {
            ContentForm::Literal => f.write_str(content),
            ContentForm::Escaped => write_escaped(content, f),
        }
    }
}

/// Write the content with its control chars and its final whitespace
/// as escape sequences
fn write_escaped(
    content: &str,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let mut chars = content.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => f.write_str("\\e")?,
            '\\' => f.write_str("\\\\")?,
            '\t' => f.write_str("\\t")?,
            '\r' => f.write_str("\\r")?,
            c if c.is_control() || (c.is_whitespace() && chars.peek().is_none()) => {
                let code = u32::from(c);
                if code <= 0xff {
                    write!(f, "\\x{code:02x}")?;
                } else {
                    write!(f, "\\u{{{code:x}}}")?;
                }
            }
            c => f.write_char(c)?,
        }
    }
    Ok(())
}

impl FromStr for RawCommandOutputLine {
    type Err = ParseRawLineError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (tag, content) = s.split_once(' ').unwrap_or((s, ""));
        let (origin, form) = match tag {
            OUT_LITERAL => (CommandStream::StdOut, ContentForm::Literal),
            ERR_LITERAL => (CommandStream::StdErr, ContentForm::Literal),
            OUT_ESCAPED => (CommandStream::StdOut, ContentForm::Escaped),
            ERR_ESCAPED => (CommandStream::StdErr, ContentForm::Escaped),
            _ => return Err(ParseRawLineError::NoTag),
        };
        let content = match form {
            ContentForm::Literal => [content, "\n"].concat(),
            ContentForm::Escaped => {
                let mut content = unescape(content)?;
                content.push('\n');
                content
            }
        };
        Ok(Self { content, origin })
    }
}

fn unescape(s: &str) -> Result<String, ParseRawLineError> {
    let mut unescaped = String::with_capacity(s.len() + 1);
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            unescaped.push(c);
            continue;
        }
        let c = match chars.next() {
            Some('e') => '\x1b',
            Some('t') => '\t',
            Some('r') => '\r',
            Some('\\') => '\\',
            Some('x') => {
                let high = chars.next().and_then(|c| c.to_digit(16));
                let low = chars.next().and_then(|c| c.to_digit(16));
                match (high, low) {
                    (Some(high), Some(low)) => char::from_u32(high * 16 + low),
                    _ => None,
                }
                .ok_or(ParseRawLineError::InvalidEscape)?
            }
            Some('u') => {
                let (code, rest) = chars
                    .as_str()
                    .strip_prefix('{')
                    .and_then(|s| s.split_once('}'))
                    .ok_or(ParseRawLineError::InvalidEscape)?;
                chars = rest.chars();
                u32::from_str_radix(code, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or(ParseRawLineError::InvalidEscape)?
            }
            _ => return Err(ParseRawLineError::InvalidEscape),
        };
        if c == '\n' {
            return Err(ParseRawLineError::InvalidEscape);
        }
        unescaped.push(c);
    }
    Ok(unescaped)
}

impl fmt::Display for ParseRawLineError {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::NoTag => write!(f, "line not starting with OUT, ERR, out or err"),
            Self::InvalidEscape => write!(f, "invalid escape sequence"),
        }
    }
}
impl std::error::Error for ParseRawLineError {}

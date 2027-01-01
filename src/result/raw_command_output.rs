use {
    crate::*,
    std::{
        fmt,
        str::FromStr,
    },
};

/// The lines of a command output, before TTY parsing, in their order of arrival.
///
/// Its text form has one line per output line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawCommandOutput {
    pub lines: Vec<RawCommandOutputLine>,
}

/// An invalid line in the text form of a command output
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseRawOutputError {
    /// 1-based
    pub line_number: usize,
    pub error: ParseRawLineError,
}

impl fmt::Display for RawCommandOutput {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        for line in &self.lines {
            writeln!(f, "{line}")?;
        }
        Ok(())
    }
}

/// Reads the text form, ignoring the blank lines and the spaces before the tags.
impl FromStr for RawCommandOutput {
    type Err = ParseRawOutputError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = Vec::new();
        for (idx, line) in s.lines().enumerate() {
            let line = line.trim_start();
            if line.is_empty() {
                continue;
            }
            let line = line.parse().map_err(|error| ParseRawOutputError {
                line_number: idx + 1,
                error,
            })?;
            lines.push(line);
        }
        Ok(Self { lines })
    }
}

impl fmt::Display for ParseRawOutputError {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "invalid command output at line {}", self.line_number)
    }
}
impl std::error::Error for ParseRawOutputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

//
// Project : Fir (西湖)
// File    : src/toml/diagnostic.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the diagnostic type of configuration errors
//

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};

/// A configuration error carrying the full dotted key path and, when the
/// error is tied to a source line, its 1-based line number.
///
/// Missing keys carry the path of the missing key and no line; command-line
/// errors carry the option name as the path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Full dotted key path (`solver.nt`), a table path, or an option name.
    pub path: String,

    /// 1-based source line, when the error is tied to one.
    pub line: Option<usize>,

    /// Human-readable description.
    pub message: String,
}

impl Diagnostic {
    /// Diagnostic at a known source line.
    ///
    /// `path` is the dotted key path, `line` the 1-based source line and
    /// `message` the description.
    pub fn at(path: &str, line: usize, message: impl Into<String>) -> Self {
        Diagnostic {
            path: path.to_string(),
            line: Some(line),
            message: message.into(),
        }
    }

    /// Diagnostic without a source line (missing key, command line).
    ///
    /// `path` is the dotted key path and `message` the description.
    pub fn without_line(path: &str, message: impl Into<String>) -> Self {
        Diagnostic {
            path: path.to_string(),
            line: None,
            message: message.into(),
        }
    }
}

impl Display for Diagnostic {
    /// Writes `path (line N): message` when both are present, `line N: message`
    /// or `path: message` when one is, and the bare message when neither is.
    ///
    /// `f` is the formatter.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match (self.line, self.path.is_empty()) {
            (Some(line), true) => write!(f, "line {line}: {}", self.message),
            (Some(line), false) => {
                write!(f, "{} (line {line}): {}", self.path, self.message)
            }
            (None, true) => write!(f, "{}", self.message),
            (None, false) => write!(f, "{}: {}", self.path, self.message),
        }
    }
}

impl Error for Diagnostic {}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `Display` of a diagnostic shows the path and the line it has.
    #[test]
    fn display_with_and_without_line() {
        assert_eq!(
            Diagnostic::at("solver.nt", 3, "boom").to_string(),
            "solver.nt (line 3): boom"
        );
        assert_eq!(
            Diagnostic::without_line("--threads", "bad").to_string(),
            "--threads: bad"
        );
    }
}

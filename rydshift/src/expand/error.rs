use std::fmt;
use std::io;
use std::string::FromUtf8Error;

/// Errors that can occur during macro expansion
#[derive(Debug)]
pub enum ExpansionError {
    /// cargo-expand is not installed
    NotInstalled,

    /// cargo expand command failed
    Failed {
        stderr: String,
        exit_code: Option<i32>,
    },

    /// Rust compilation error during expansion
    CompilationError(String),

    /// No Cargo.toml found in parent directories
    ManifestNotFound,

    /// IO error (file read, process spawn, etc.)
    Io(io::Error),

    /// Invalid UTF-8 in cargo expand output
    InvalidUtf8(FromUtf8Error),

    /// Expansion timed out
    Timeout,
}

impl fmt::Display for ExpansionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExpansionError::NotInstalled => {
                write!(
                    f,
                    "Error: cargo-expand is not installed.\n\
                     Install it with: cargo install cargo-expand\n\
                     Or use --no-expand to skip macro expansion."
                )
            }
            ExpansionError::Failed { stderr, exit_code } => {
                write!(f, "Error: cargo expand failed")?;
                if let Some(code) = exit_code {
                    write!(f, " (exit code {})", code)?;
                }
                if !stderr.is_empty() {
                    write!(f, "\n{}", stderr)?;
                }
                Ok(())
            }
            ExpansionError::CompilationError(msg) => {
                write!(f, "Error: Failed to expand macros\n{}", msg)
            }
            ExpansionError::ManifestNotFound => {
                write!(
                    f,
                    "Error: No Cargo.toml found in parent directories.\n\
                     Macro expansion requires a Cargo project.\n\
                     Use --no-expand to transpile without macro expansion."
                )
            }
            ExpansionError::Io(e) => {
                write!(f, "Error: {}", e)
            }
            ExpansionError::InvalidUtf8(e) => {
                write!(f, "Error: Invalid UTF-8 in cargo expand output: {}", e)
            }
            ExpansionError::Timeout => {
                write!(
                    f,
                    "Error: cargo expand timed out.\n\
                     The macro expansion process took too long and was terminated."
                )
            }
        }
    }
}

impl std::error::Error for ExpansionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ExpansionError::Io(e) => Some(e),
            ExpansionError::InvalidUtf8(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ExpansionError {
    fn from(err: io::Error) -> Self {
        ExpansionError::Io(err)
    }
}

impl From<FromUtf8Error> for ExpansionError {
    fn from(err: FromUtf8Error) -> Self {
        ExpansionError::InvalidUtf8(err)
    }
}

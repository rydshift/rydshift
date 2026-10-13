//! Runner errors and command-line argument parsing.

use std::env;
use std::fmt;
use std::io;

#[derive(Debug)]
pub(super) enum RunnerError {
    Message(String),
    Io { context: String, source: io::Error },
}

impl RunnerError {
    pub(super) fn io(context: impl Into<String>, source: io::Error) -> Self {
        Self::Io {
            context: context.into(),
            source,
        }
    }
}

impl fmt::Display for RunnerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Message(message) => formatter.write_str(message),
            Self::Io { context, source } => write!(formatter, "{context}: {source}"),
        }
    }
}

impl std::error::Error for RunnerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Message(_) => None,
            Self::Io { source, .. } => Some(source),
        }
    }
}

pub(super) struct Config {
    pub(super) verbose: bool,
    pub(super) no_run: bool,
    pub(super) requested_modules: Vec<String>,
}

pub(super) enum Arguments {
    Run(Config),
    Help,
}

pub(super) fn parse_arguments() -> Result<Arguments, RunnerError> {
    let mut verbose = false;
    let mut no_run = false;
    let mut requested_modules = Vec::new();
    for argument in env::args().skip(1) {
        match argument.as_str() {
            "-v" | "--verbose" => verbose = true,
            "--no-run" => no_run = true,
            "-h" | "--help" => return Ok(Arguments::Help),
            _ if argument.starts_with('-') => {
                return Err(RunnerError::Message(format!(
                    "unknown option `{argument}`; use --help for usage"
                )));
            }
            _ => requested_modules.push(argument),
        }
    }
    Ok(Arguments::Run(Config {
        verbose,
        no_run,
        requested_modules,
    }))
}

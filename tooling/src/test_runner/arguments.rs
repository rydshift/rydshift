//! Runner errors and command-line argument parsing.

use std::collections::BTreeSet;
use std::env;
use std::fmt;
use std::io;
use std::num::NonZeroUsize;
use std::thread;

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
    /// How many fixture entries run at once.
    pub(super) jobs: usize,
    /// The suites to run, by package; every suite when empty.
    pub(super) requested_suites: Vec<String>,
    pub(super) requested_modules: Vec<String>,
    /// The reject fixtures named `fail/<name>`, by name: each checked alone.
    pub(super) requested_rejections: BTreeSet<String>,
    /// The back ends to check, by name; every one of the repository when empty.
    pub(super) back_ends: Vec<String>,
    /// Whether the run covers only what the record of the last runs says failed.
    pub(super) failed: bool,
}

/// The back ends of the repository, which the runner checks when none is named.
pub(super) const BACK_ENDS: [&str; 2] = ["typescript", "swift"];

impl Config {
    /// The back ends the run checks.
    pub(super) fn back_ends(&self) -> Vec<String> {
        if self.back_ends.is_empty() {
            BACK_ENDS.map(str::to_owned).to_vec()
        } else {
            self.back_ends.clone()
        }
    }

    /// Whether the run covers everything: only then do the checks that belong to no one
    /// module (binaries, rejections) run.
    pub(super) fn is_full(&self) -> bool {
        self.requested_modules.is_empty() && self.requested_rejections.is_empty()
    }

    /// Whether the run covers the suite of `package`.
    pub(super) fn names_suite(&self, package: &str) -> bool {
        self.requested_suites.is_empty() || self.requested_suites.iter().any(|name| name == package)
    }
}

pub(super) enum Arguments {
    Run(Config),
    Help,
}

pub(super) const USAGE: &str = "usage: test-runner [-v|--verbose] [--no-run] [--jobs <count>] [--backend <name>] [--failed | [--suite <package>] [MODULE | fail/<reject fixture> ...]]";

pub(super) fn parse_arguments() -> Result<Arguments, RunnerError> {
    let mut verbose = false;
    let mut no_run = false;
    let mut jobs = None;
    let mut requested_suites = Vec::new();
    let mut requested_modules = Vec::new();
    let mut requested_rejections = BTreeSet::new();
    let mut back_ends = Vec::new();
    let mut failed = false;
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-v" | "--verbose" => verbose = true,
            "--no-run" => no_run = true,
            "-h" | "--help" => return Ok(Arguments::Help),
            "--failed" => failed = true,
            "--jobs" => {
                let value = arguments
                    .next()
                    .ok_or_else(|| RunnerError::Message("--jobs needs a count".to_owned()))?;
                let count = value
                    .parse::<NonZeroUsize>()
                    .map_err(|_| RunnerError::Message(format!("invalid --jobs count `{value}`")))?;
                jobs = Some(count.get());
            }
            "--suite" => requested_suites.push(
                arguments
                    .next()
                    .ok_or_else(|| RunnerError::Message("--suite needs a package".to_owned()))?,
            ),
            "--backend" => back_ends.push(
                arguments
                    .next()
                    .ok_or_else(|| RunnerError::Message("--backend needs a name".to_owned()))?,
            ),
            _ if argument.starts_with('-') => {
                return Err(RunnerError::Message(format!(
                    "unknown option `{argument}`; use --help for usage"
                )));
            }
            _ => match argument.strip_prefix("fail/") {
                Some(rejection) => {
                    requested_rejections.insert(rejection.trim_end_matches(".rs").to_owned());
                }
                None => requested_modules.push(argument),
            },
        }
    }
    if failed
        && !(requested_suites.is_empty()
            && requested_modules.is_empty()
            && requested_rejections.is_empty())
    {
        return Err(RunnerError::Message(
            "--failed runs what the record names, with no suite or module".to_owned(),
        ));
    }
    let jobs = match jobs {
        Some(jobs) => jobs,
        None => thread::available_parallelism()
            .map_err(|error| RunnerError::io("failed to read the available parallelism", error))?
            .get(),
    };
    Ok(Arguments::Run(Config {
        verbose,
        no_run,
        jobs,
        requested_suites,
        requested_modules,
        requested_rejections,
        back_ends,
        failed,
    }))
}

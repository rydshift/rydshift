//! Runner errors and command-line argument parsing.

use std::collections::BTreeSet;
use std::env;
use std::fmt;
use std::io;
use std::num::NonZeroUsize;
use std::thread;

use super::suites::Suite;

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
    /// The suites to run, by package; the parity suite when empty.
    pub(super) requested_suites: Vec<String>,
    pub(super) requested_modules: Vec<String>,
    /// The reject fixtures named `fail/<name>`, by name: each checked alone.
    pub(super) requested_rejections: BTreeSet<String>,
    /// The projects named `project/<name>`, by name.
    pub(super) requested_projects: BTreeSet<String>,
    /// The back ends to check, by name; every one of the repository when empty.
    pub(super) back_ends: Vec<String>,
    /// Whether the run covers only what the record of the last runs says failed.
    pub(super) failed: bool,
    /// The builds of each suite to run, by name: `plain`, `published`, or a strategy's
    /// suffix; every one when empty.
    pub(super) requested_variants: Vec<String>,
}

/// Where the parity suite's packages are: a run that names no suite builds them, and the
/// fixture packages only where a module named or the record of the last runs reaches them.
const PARITY: &str = "tooling/testground";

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
    /// module (binaries, rejections, layouts, projects) run.
    pub(super) fn is_full(&self) -> bool {
        self.requested_modules.is_empty()
            && self.requested_rejections.is_empty()
            && self.requested_projects.is_empty()
    }

    /// Whether the run covers the build of each suite named `variant`.
    pub(super) fn names_variant(&self, variant: &str) -> bool {
        self.requested_variants.is_empty()
            || self.requested_variants.iter().any(|name| name == variant)
    }

    /// Whether the run covers `suite`: the suites named, or with none named the parity suite,
    /// and a fixture package where a module named or the record of the last runs reaches it.
    pub(super) fn names_suite(&self, suite: &Suite) -> bool {
        if !self.requested_suites.is_empty() {
            return self
                .requested_suites
                .iter()
                .any(|name| name == suite.package);
        }
        suite.directory.starts_with(PARITY) || self.failed || !self.requested_modules.is_empty()
    }
}

pub(super) enum Arguments {
    Run(Config),
    /// The run a stopped session left, its own command line run again.
    Resume,
    Help,
}

pub(super) const USAGE: &str = "usage: test-runner --resume | [-v|--verbose] [--no-run] [--jobs <count>] [--backend <name>] [--variant <plain|published|strategy>] [--failed | [--suite <package>] [MODULE | fail/<reject fixture> | project/<project> ...]]";

/// The command line this process was given.
pub(super) fn command_line() -> Vec<String> {
    env::args().skip(1).collect()
}

/// What `arguments` ask for: `--resume` alone goes on with the run a stopped session left.
pub(super) fn parse_arguments(arguments: &[String]) -> Result<Arguments, RunnerError> {
    if arguments.iter().any(|argument| argument == "--resume") {
        return if arguments.len() == 1 {
            Ok(Arguments::Resume)
        } else {
            Err(RunnerError::Message(
                "--resume runs the stopped run's own command again; name nothing else".to_owned(),
            ))
        };
    }
    let mut verbose = false;
    let mut no_run = false;
    let mut jobs = None;
    let mut requested_suites = Vec::new();
    let mut requested_modules = Vec::new();
    let mut requested_rejections = BTreeSet::new();
    let mut requested_projects = BTreeSet::new();
    let mut back_ends = Vec::new();
    let mut failed = false;
    let mut requested_variants = Vec::new();
    let mut arguments = arguments.iter().cloned();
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
                let count = value.parse::<NonZeroUsize>().map_err(|error| {
                    RunnerError::Message(format!("invalid --jobs count `{value}`: {error}"))
                })?;
                jobs = Some(count.get());
            }
            "--suite" => requested_suites.push(
                arguments
                    .next()
                    .ok_or_else(|| RunnerError::Message("--suite needs a package".to_owned()))?,
            ),
            "--variant" => requested_variants.push(arguments.next().ok_or_else(|| {
                RunnerError::Message("--variant needs a build's name".to_owned())
            })?),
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
            _ => {
                if let Some(rejection) = argument.strip_prefix("fail/") {
                    requested_rejections.insert(rejection.trim_end_matches(".rs").to_owned());
                } else if let Some(project) = argument.strip_prefix("project/") {
                    requested_projects.insert(project.to_owned());
                } else {
                    requested_modules.push(argument);
                }
            }
        }
    }
    if failed
        && !(requested_suites.is_empty()
            && requested_modules.is_empty()
            && requested_rejections.is_empty()
            && requested_projects.is_empty())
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
        requested_projects,
        back_ends,
        failed,
        requested_variants,
    }))
}

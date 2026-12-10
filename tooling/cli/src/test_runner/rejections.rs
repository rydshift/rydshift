//! Compilation checks for programs that the compiler must reject.
//!
//! A reject fixture is `tooling/fixtures/fail/<name>.rs`, compiled alone, or a package
//! `tooling/fixtures/fail/<name>/` built through its manifest. Its sources say what the compiler must
//! report:
//!
//! - `//~ ERROR <text>`: an error whose message contains `<text>`, at this line.
//! - `//~^ ERROR <text>`: the same at the line above; each further `^` is one line higher.
//! - `//~? ERROR <text>`: the same with no location, for an error that has none.
//! - `HELP` in place of `ERROR`: a help note with that text on the error found there.
//!
//! A single file may start with `//@ flags: <arguments>` and `//@ kind: bin`. A package may be
//! built against some of its dependencies published, or packaged, as `published.rs` says.
//! `//@ backend: <name>`, in a file or in any source of a package, holds only that back end to
//! the expectations: they are worded by it, or follow from what it expresses.

mod diagnostics;
mod expectations;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::arguments::{Config, RunnerError};
use super::capabilities::Status;
use super::held::rejection_key;
use super::pool::run_in_pool;
use super::process::{
    BUILD_TIMEOUT, BackEnd, Compiler, ProcessOutput, remove_directory, run_command, text,
};
use super::published::{Rejected, publish, rejected};
use super::selection::Checks;
use diagnostics::{Diagnostic, parse_diagnostics};
use expectations::{Expectation, Level, read_program};

pub(super) struct RejectReport {
    pub(super) name: String,
    /// Why the compiler's response was wrong, or `None` when it rejected the program as
    /// expected.
    pub(super) problem: Option<String>,
}

/// A program the compiler must reject, and what it must say.
struct Rejection {
    name: String,
    command: Command,
    expected: Vec<Expectation>,
    /// The directory the compiler must leave without a file: a single file is one module, so
    /// a rejected one has no output at all.
    unwritten: Option<PathBuf>,
}

/// The fixtures in `directory`: each program in a file of its own, and each package.
pub(super) fn list_fixtures(directory: &Path) -> Result<Vec<PathBuf>, RunnerError> {
    let listing = fs::read_dir(directory).map_err(|error| {
        RunnerError::io(format!("failed to list {}", directory.display()), error)
    })?;
    let mut fixtures = Vec::new();
    for entry in listing {
        let path = entry
            .map_err(|error| {
                RunnerError::io(format!("failed to list {}", directory.display()), error)
            })?
            .path();
        if path.extension().is_some_and(|extension| extension == "rs")
            || path.join("Cargo.toml").is_file()
        {
            fixtures.push(path);
        }
    }
    fixtures.sort();
    Ok(fixtures)
}

fn rust_sources(directory: &Path, sources: &mut Vec<PathBuf>) -> Result<(), RunnerError> {
    let listing = fs::read_dir(directory).map_err(|error| {
        RunnerError::io(format!("failed to list {}", directory.display()), error)
    })?;
    for entry in listing {
        let path = entry
            .map_err(|error| {
                RunnerError::io(format!("failed to list {}", directory.display()), error)
            })?
            .path();
        if path.is_dir() {
            rust_sources(&path, sources)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            sources.push(path);
        }
    }
    Ok(())
}

/// Whether `back_end` is held to expectations a fixture says are `of` one back end, or of all.
fn holds(of: Option<&str>, back_end: &BackEnd) -> bool {
    of.is_none_or(|name| name == back_end.name)
}

/// The back end the directives of `fixture` hold alone to it, if they name one.
fn named_back_end(fixture: &Path) -> Result<Option<String>, RunnerError> {
    if !fixture.is_dir() {
        let located = fixture.file_name().map_or(fixture, Path::new);
        let (directives, _) = read_program(fixture, located)?;
        return Ok(directives.back_end);
    }
    let mut sources = Vec::new();
    rust_sources(&fixture.join("src"), &mut sources)?;
    sources.sort();
    let mut named = None;
    for source in sources {
        let located = source.strip_prefix(fixture).unwrap_or(&source);
        let (directives, _) = read_program(&source, located)?;
        named = named.or(directives.back_end);
    }
    Ok(named)
}

/// How `fixture` is compiled and what it must report, or `None` when its expectations are
/// another back end's.
fn rejection(
    fixture: &Path,
    root: &Path,
    rydshift: &Compiler,
    back_end: &BackEnd,
    verbose: bool,
) -> Result<Option<Rejection>, RunnerError> {
    let name = fixture
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let output_directory = back_end.output(root, "fail").join(&name);
    remove_directory(&output_directory)?;
    if fixture.is_dir() {
        let mut sources = Vec::new();
        rust_sources(&fixture.join("src"), &mut sources)?;
        sources.sort();
        let mut expected = Vec::new();
        let mut of = None;
        for source in sources {
            let located = source.strip_prefix(fixture).unwrap_or(&source);
            let (directives, expectations) = read_program(&source, located)?;
            if directives.compile_a_file() {
                return Err(RunnerError::Message(format!(
                    "{}: a package is configured by its manifest and rydshift.toml, not by directives",
                    source.display()
                )));
            }
            of = of.or(directives.back_end);
            expected.extend(expectations);
        }
        if !holds(of.as_deref(), back_end) {
            return Ok(None);
        }
        let mut command = match rejected(&name) {
            None => rydshift.command(back_end, "build"),
            Some(Rejected::Packaged(package)) => {
                let mut command = rydshift.command(back_end, "package");
                command.args(["--name", package]);
                command
            }
            Some(Rejected::Against(packages)) => {
                let variant = publish(&name, packages, root, rydshift, back_end, verbose)?
                    .map_err(|failure| RunnerError::Message(format!("{name}: {failure}")))?;
                let mut command = rydshift.command(back_end, "build");
                if let Some(registry) = variant.registry {
                    command.env("RYDSHIFT_REGISTRY", registry);
                }
                command
            }
        };
        // A target directory outside the fixture, so building one leaves nothing in the tree.
        command
            .arg("--manifest-path")
            .arg(fixture.join("Cargo.toml"))
            .arg("--out")
            .arg(&output_directory)
            .env(
                "CARGO_TARGET_DIR",
                back_end.output(root, "fail-build").join(&name),
            );
        return Ok(Some(Rejection {
            name,
            command,
            expected,
            unwritten: None,
        }));
    }
    let located = fixture.file_name().map_or(fixture, Path::new);
    let (directives, expected) = read_program(fixture, located)?;
    if !holds(directives.back_end.as_deref(), back_end) {
        return Ok(None);
    }
    let mut command = rydshift.command(back_end, "compile");
    if directives.binary {
        command.arg("--bin");
    }
    command
        .args(&directives.flags)
        .arg(fixture)
        .arg("--out")
        .arg(&output_directory);
    Ok(Some(Rejection {
        name,
        command,
        expected,
        unwritten: Some(output_directory),
    }))
}

fn matches(diagnostic: &Diagnostic, expectation: &Expectation) -> bool {
    let located = match &expectation.location {
        None => true,
        Some((file, line)) => diagnostic
            .location
            .as_ref()
            .is_some_and(|(path, found)| found == line && Path::new(path).ends_with(file)),
    };
    located
        && match expectation.level {
            Level::Error => diagnostic.says(&expectation.text),
            Level::Help => diagnostic.helps(&expectation.text),
        }
}

/// Whether there is a file at `path` or anywhere under it. What cannot be read is not shown
/// to be empty, and counts as one.
fn holds_a_file(path: &Path) -> bool {
    match std::fs::read_dir(path) {
        Ok(mut entries) => {
            entries.any(|entry| entry.map_or(true, |entry| holds_a_file(&entry.path())))
        }
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    }
}

/// What is wrong with how the compiler answered, if anything.
fn judge(
    expected: &[Expectation],
    unwritten: Option<&Path>,
    output: &ProcessOutput,
) -> Option<String> {
    let stderr = text(&output.stderr);
    if expected.is_empty() {
        return Some("no `//~` expectations".to_owned());
    }
    if output.timed_out {
        return Some("timed out".to_owned());
    }
    if output.status.success() {
        return Some("compiled successfully".to_owned());
    }
    if output.status.code() == Some(101) || stderr.contains("internal compiler error") {
        return Some(format!("the compiler crashed:\n{stderr}"));
    }
    if unwritten.is_some_and(holds_a_file) {
        return Some("wrote output despite errors".to_owned());
    }
    let diagnostics = parse_diagnostics(&stderr);
    let mut problems: Vec<String> = expected
        .iter()
        .filter(|expectation| {
            !diagnostics
                .iter()
                .any(|diagnostic| matches(diagnostic, expectation))
        })
        .map(|expectation| format!("missing {expectation}"))
        .collect();
    problems.extend(
        diagnostics
            .iter()
            .filter(|diagnostic| {
                !expected.iter().any(|expectation| {
                    expectation.level == Level::Error && matches(diagnostic, expectation)
                })
            })
            .map(|diagnostic| format!("unexpected {diagnostic}")),
    );
    (!problems.is_empty()).then(|| problems.join("; "))
}

/// Compiles each program in `tooling/fixtures/fail/` that `back_end` is held to, several at a time, and
/// checks that the compiler rejects it with exactly the expected diagnostics.
pub(super) fn check_rejections(
    root: &Path,
    rydshift: &Compiler,
    back_end: &BackEnd,
    config: &Config,
    checks: &Checks<'_>,
) -> Result<Vec<RejectReport>, RunnerError> {
    let mut fixtures = Vec::new();
    for fixture in list_fixtures(&root.join("tooling/fixtures/fail"))? {
        let Some(name) = fixture
            .file_stem()
            .map(|name| name.to_string_lossy().into_owned())
        else {
            continue;
        };
        let builds = holds(named_back_end(&fixture)?.as_deref(), back_end);
        if back_end.held.checked(&rejection_key(&name), builds)? == Status::Held
            && checks.covers(&name)
        {
            fixtures.push(fixture);
        }
    }
    let judged = run_in_pool(fixtures, config.jobs, |fixture| {
        let Some(Rejection {
            name,
            command,
            expected,
            unwritten,
        }) = rejection(&fixture, root, rydshift, back_end, config.verbose)?
        else {
            return Ok(None);
        };
        let output = run_command(command, root, BUILD_TIMEOUT, config.verbose)?;
        Ok(Some(RejectReport {
            name,
            problem: judge(&expected, unwritten.as_deref(), &output),
        }))
    })?;
    let mut reports = Vec::new();
    for report in judged {
        reports.extend(report?);
    }
    Ok(reports)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::process::finished;
    use super::expectations::{Expectation, Level};
    use super::{holds_a_file, judge};

    fn error_at(line: usize, text: &str) -> Expectation {
        Expectation {
            level: Level::Error,
            location: Some(("program.rs".to_owned(), line)),
            text: text.to_owned(),
        }
    }

    const REJECTED: &str = "\
error: rydshift: unions are not supported
 --> /work/fixtures/fail/program.rs:3:1
  |
  = help: opt in

error: aborting due to 1 previous error
";

    #[test]
    fn the_expected_error_at_its_line_is_a_rejection() {
        let output = finished(1, "", REJECTED);
        assert_eq!(
            judge(&[error_at(3, "unions are not supported")], None, &output),
            None
        );
        let help = Expectation {
            level: Level::Help,
            location: Some(("program.rs".to_owned(), 3)),
            text: "opt in".to_owned(),
        };
        assert_eq!(
            judge(
                &[error_at(3, "unions are not supported"), help],
                None,
                &output
            ),
            None
        );
    }

    #[test]
    fn an_error_at_another_line_is_both_missing_and_unexpected() {
        let output = finished(1, "", REJECTED);
        assert_eq!(
            judge(&[error_at(4, "unions are not supported")], None, &output),
            Some(
                "missing error `unions are not supported` at program.rs:4; unexpected `error: rydshift: unions are not supported` at /work/fixtures/fail/program.rs:3"
                    .to_owned()
            )
        );
    }

    #[test]
    fn an_error_nothing_expected_fails_the_fixture() {
        let stderr = format!("error: rydshift: another problem\n --> program.rs:9:1\n{REJECTED}");
        let output = finished(1, "", &stderr);
        assert_eq!(
            judge(&[error_at(3, "unions are not supported")], None, &output),
            Some("unexpected `error: rydshift: another problem` at program.rs:9".to_owned())
        );
    }

    #[test]
    fn only_a_file_is_output() {
        let root = std::env::temp_dir().join(format!("rydshift-holds-{}", std::process::id()));
        let nested = root.join("bin");
        assert_eq!(
            std::fs::create_dir_all(&nested).map_err(|error| error.kind()),
            Ok(())
        );
        assert!(!holds_a_file(&root));
        assert!(!holds_a_file(&root.join("absent")));
        assert_eq!(
            std::fs::write(nested.join("tool.ts"), "").map_err(|error| error.kind()),
            Ok(())
        );
        assert!(holds_a_file(&root));
        assert_eq!(
            std::fs::remove_dir_all(&root).map_err(|error| error.kind()),
            Ok(())
        );
    }

    #[test]
    fn success_a_crash_and_written_output_are_failures() {
        let expected = [error_at(3, "unions are not supported")];
        assert_eq!(
            judge(&expected, None, &finished(0, "", "")),
            Some("compiled successfully".to_owned())
        );
        assert!(
            judge(
                &expected,
                None,
                &finished(101, "", "thread 'rustc' panicked")
            )
            .is_some_and(|problem| problem.starts_with("the compiler crashed"))
        );
        assert_eq!(
            judge(&expected, Some(Path::new("/")), &finished(1, "", REJECTED)),
            Some("wrote output despite errors".to_owned())
        );
        assert_eq!(
            judge(&[], None, &finished(1, "", REJECTED)),
            Some("no `//~` expectations".to_owned())
        );
    }
}

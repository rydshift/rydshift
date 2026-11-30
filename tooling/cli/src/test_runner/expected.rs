//! What a suite of a platform's bindings is held to: what the Rust does, which no native run
//! can show, written in its `expected/` directory. Each entry's stdout is
//! `<module>.<entry>.txt`, and an entry that panics has its message in `<module>.<entry>.panic`.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use super::arguments::RunnerError;
use super::compare::Outcome;
use super::fixtures::declared_modules;
use super::process::ProcessOutput;
use super::suites::Suite;

/// Where `suite` says what its entries do.
pub(super) fn directory(root: &Path, suite: &Suite) -> PathBuf {
    root.join(suite.directory).join("expected")
}

/// Each module's entries, as the suite's `expected/` names them: at least one of every module.
pub(super) fn entries(
    root: &Path,
    suite: &Suite,
) -> Result<BTreeMap<String, Vec<String>>, RunnerError> {
    let directory = directory(root, suite);
    let listing = fs::read_dir(&directory).map_err(|error| {
        RunnerError::io(format!("failed to list {}", directory.display()), error)
    })?;
    let mut entries: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for item in listing {
        let path = item
            .map_err(|error| {
                RunnerError::io(format!("failed to list {}", directory.display()), error)
            })?
            .path();
        if path.extension().is_none_or(|extension| extension != "txt") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default();
        let Some((module, entry)) = stem.split_once('.') else {
            return Err(RunnerError::Message(format!(
                "{} is not named <module>.<entry>.txt",
                path.display()
            )));
        };
        entries
            .entry(module.to_owned())
            .or_default()
            .push(entry.to_owned());
    }
    for names in entries.values_mut() {
        names.sort();
    }
    for module in declared_modules(root, suite)?.into_keys() {
        if !entries.contains_key(&module) {
            return Err(RunnerError::Message(format!(
                "{}::{module} has no entry in {}: what nothing is expected of is never run",
                suite.package,
                directory.display()
            )));
        }
    }
    Ok(entries)
}

/// What the Rust of `module`'s `entry` does: the stdout written for it, ended by the panic
/// written for it where there is one.
pub(super) fn outcome(directory: &Path, module: &str, entry: &str) -> Result<Outcome, RunnerError> {
    let stdout_path = directory.join(format!("{module}.{entry}.txt"));
    let stdout = fs::read(&stdout_path).map_err(|error| {
        RunnerError::io(format!("failed to read {}", stdout_path.display()), error)
    })?;
    let panic_path = directory.join(format!("{module}.{entry}.panic"));
    let panic = match fs::read(&panic_path) {
        Ok(message) => Some(message),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => {
            return Err(RunnerError::io(
                format!("failed to read {}", panic_path.display()),
                error,
            ));
        }
    };
    let code = if panic.is_some() { 101 } else { 0 };
    Ok(Outcome {
        process: ProcessOutput {
            status: ExitStatus::from_raw(code << 8),
            stdout,
            stderr: Vec::new(),
            timed_out: false,
        },
        panic,
    })
}

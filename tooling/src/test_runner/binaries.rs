//! Binary fixture discovery, execution, and reports.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use super::arguments::RunnerError;
use super::compare::{EntryReport, compare_binary};
use super::fixtures::CompileFailure;
use super::process::{RUN_TIMEOUT, required_binary, run_command};
use super::reports::Verdict;
use super::suites::Suite;

pub(super) struct BinaryReport {
    pub(super) name: String,
    pub(super) compile_failure: Option<CompileFailure>,
    pub(super) type_errors: Vec<String>,
    pub(super) comparison: Option<EntryReport>,
}

impl BinaryReport {
    pub(super) fn type_checked(&self) -> bool {
        self.compile_failure.is_none() && self.type_errors.is_empty()
    }
}

impl Verdict for BinaryReport {
    fn name(&self) -> &str {
        &self.name
    }

    fn passed(&self, no_run: bool) -> bool {
        self.type_checked()
            && (no_run
                || self
                    .comparison
                    .as_ref()
                    .is_some_and(|comparison| comparison.passed))
    }
}

/// The binaries of a suite: the programs in its `src/bin/`, when it has one.
pub(super) fn list_binaries(root: &Path, suite: &Suite) -> Result<Vec<String>, RunnerError> {
    let directory = root.join(suite.directory).join("src/bin");
    let listing = match fs::read_dir(&directory) {
        Ok(listing) => listing,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(RunnerError::io(
                format!("failed to list {}", directory.display()),
                error,
            ));
        }
    };
    let mut binaries = Vec::new();
    for entry in listing {
        let path = entry
            .map_err(|error| {
                RunnerError::io(format!("failed to list {}", directory.display()), error)
            })?
            .path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            let Some(stem) = path.file_stem() else {
                return Err(RunnerError::Message(format!(
                    "binary fixture {} has no file stem",
                    path.display()
                )));
            };
            binaries.push(stem.to_string_lossy().into_owned());
        }
    }
    binaries.sort();
    Ok(binaries)
}

pub(super) fn run_binary(
    name: &str,
    root: &Path,
    output_directory: &Path,
    import_map: Option<&Path>,
    verbose: bool,
) -> Result<EntryReport, RunnerError> {
    let native_path = required_binary(root, name)?;
    let mut native_command = Command::new(native_path);
    native_command.env("RUST_BACKTRACE", "0");
    let native = run_command(native_command, root, RUN_TIMEOUT, verbose)?;
    let generated_path = output_directory.join("bin").join(format!("{name}.ts"));
    let mut generated_command = Command::new("deno");
    generated_command.arg("run").arg("-A");
    if let Some(import_map) = import_map {
        generated_command.arg("--import-map").arg(import_map);
    }
    generated_command.arg(generated_path);
    let generated = run_command(generated_command, root, RUN_TIMEOUT, verbose)?;
    Ok(compare_binary(name, &native, &generated))
}

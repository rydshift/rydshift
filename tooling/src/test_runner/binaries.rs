//! Binary fixture discovery, execution, and reports.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::arguments::RunnerError;
use super::compare::{EntryReport, compare_binary};
use super::fixtures::CompileFailure;
use super::process::{RUN_TIMEOUT, required_binary, run_command};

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

    pub(super) fn passed(&self) -> bool {
        self.type_checked()
            && self
                .comparison
                .as_ref()
                .is_some_and(|comparison| comparison.passed)
    }
}

pub(super) fn list_binaries(root: &Path) -> Result<Vec<String>, RunnerError> {
    let directory = root.join("fixtures/src/bin");
    let listing = fs::read_dir(&directory).map_err(|error| {
        RunnerError::io(format!("failed to list {}", directory.display()), error)
    })?;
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
    if binaries.is_empty() {
        return Err(RunnerError::Message(format!(
            "no binary fixtures found in {}",
            directory.display()
        )));
    }
    Ok(binaries)
}

pub(super) fn run_binary(
    name: &str,
    root: &Path,
    output_directory: &Path,
    verbose: bool,
) -> Result<EntryReport, RunnerError> {
    let native_path = required_binary(root, name)?;
    let mut native_command = Command::new(native_path);
    native_command.env("RUST_BACKTRACE", "0");
    let native = run_command(native_command, root, RUN_TIMEOUT, verbose)?;
    let generated = output_directory.join("bin").join(format!("{name}.ts"));
    let mut typescript_command = Command::new("deno");
    typescript_command.arg("run").arg("-A").arg(generated);
    let typescript = run_command(typescript_command, root, RUN_TIMEOUT, verbose)?;
    Ok(compare_binary(name, native, typescript))
}

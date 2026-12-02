//! Binary fixture discovery, execution, and reports.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::arguments::RunnerError;
use super::compare::binary::compare_binary;
use super::compare::{EntryReport, Outcome};
use super::fixtures::CompileFailure;
use super::natives::{NativeKey, NativeRuns};
use super::process::{BUILD_TIMEOUT, RUN_TIMEOUT, require_success, run_command};
use super::reports::Verdict;
use super::suite::Tools;
use super::suites::{Run, Suite};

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

/// Where the native builds of a suite's binaries are: the workspace's, which `pixi run build`
/// builds, or for a package that is a workspace of its own, its own, which this builds.
pub(super) fn native_binaries(
    root: &Path,
    suite: &Suite,
    natives: &NativeRuns,
    verbose: bool,
) -> Result<PathBuf, RunnerError> {
    match suite.run {
        Run::Compared | Run::Never | Run::Expected => Ok(root.join("target/debug")),
        Run::Binaries => natives.built(suite.package, || {
            let package = root.join(suite.directory);
            let mut command = Command::new("cargo");
            command
                .arg("build")
                .arg("--bins")
                .arg("--manifest-path")
                .arg(package.join("Cargo.toml"));
            let output = run_command(command, root, BUILD_TIMEOUT, verbose)?;
            require_success(&format!("the native build of `{}`", suite.package), output)?;
            Ok(package.join("target/debug"))
        }),
    }
}

/// Runs the binary `name` natively and as `tools`' back end generated it under
/// `output_directory`, and compares the two.
pub(super) fn run_binary(
    name: &str,
    native_binaries: &Path,
    output_directory: &Path,
    conformance_arguments: &[std::ffi::OsString],
    tools: &Tools,
    verbose: bool,
) -> Result<EntryReport, RunnerError> {
    let root = tools.root.as_path();
    let native_path = native_binaries.join(format!("{name}{}", env::consts::EXE_SUFFIX));
    if !native_path.is_file() {
        return Err(RunnerError::Message(format!(
            "the native build of the binary `{name}` is missing at {}",
            native_path.display()
        )));
    }
    let native = tools
        .natives
        .outcome(NativeKey::Binary(native_path.clone()), || {
            let mut native_command = Command::new(&native_path);
            native_command.env("RUST_BACKTRACE", "0");
            Ok(Outcome {
                process: run_command(native_command, root, RUN_TIMEOUT, verbose)?,
                panic: None,
            })
        })?
        .process;
    let description = &tools.back_end.description;
    let mut generated_command = tools.back_end.conformance("run-binary", root);
    generated_command
        .arg("--out")
        .arg(output_directory)
        .args(["--binary", name])
        .arg("--file")
        .arg(description.layout.binary_file(output_directory, name))
        .args(conformance_arguments);
    let generated = run_command(generated_command, root, RUN_TIMEOUT, verbose)?;
    Ok(compare_binary(
        name,
        &native,
        &generated,
        &description.panic_header,
        description.locations,
    ))
}

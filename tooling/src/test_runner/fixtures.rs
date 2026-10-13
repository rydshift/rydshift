//! Fixture discovery, selection, runtime building, and compilation.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, ExitStatus};

use super::arguments::{Config, RunnerError};
use super::process::{
    RUN_TIMEOUT, TOOL_TIMEOUT, process_failure, require_success, run_command, text,
};

pub(super) struct CompileFailure {
    pub(super) status: ExitStatus,
    pub(super) stdout: Vec<u8>,
    pub(super) stderr: Vec<u8>,
    pub(super) timed_out: bool,
}

pub(super) struct FixtureCompilation {
    pub(super) modules: BTreeMap<String, CompileFailure>,
    pub(super) binaries: BTreeMap<String, CompileFailure>,
}

pub(super) fn list_entries(
    fixture_probe: &Path,
    root: &Path,
    verbose: bool,
) -> Result<BTreeMap<String, Vec<String>>, RunnerError> {
    let mut command = Command::new(fixture_probe);
    command.arg("--list");
    let output = run_command(command, root, RUN_TIMEOUT, verbose)?;
    if !output.status.success() || output.timed_out {
        return Err(RunnerError::Message(format!(
            "fixture-probe --list failed\n{}",
            process_failure(&output)
        )));
    }
    let listing = String::from_utf8(output.stdout).map_err(|error| {
        RunnerError::Message(format!(
            "fixture-probe --list returned invalid UTF-8: {error}"
        ))
    })?;
    let mut result: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (line_index, line) in listing.lines().enumerate() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() != 2 {
            return Err(RunnerError::Message(format!(
                "fixture-probe --list line {} is malformed: {line:?}",
                line_index + 1
            )));
        }
        let entries = result.entry(fields[0].to_owned()).or_default();
        if entries.iter().any(|entry| entry == fields[1]) {
            return Err(RunnerError::Message(format!(
                "fixture-probe --list contains duplicate `{} {}`",
                fields[0], fields[1]
            )));
        }
        entries.push(fields[1].to_owned());
    }
    if result.is_empty() {
        return Err(RunnerError::Message(
            "fixture-probe --list returned no fixtures".to_owned(),
        ));
    }
    Ok(result)
}

pub(super) fn select_modules(
    config: &Config,
    entries: &BTreeMap<String, Vec<String>>,
) -> Result<Vec<String>, RunnerError> {
    if config.requested_modules.is_empty() {
        return Ok(entries.keys().cloned().collect());
    }
    let mut selected = Vec::new();
    let mut seen = BTreeSet::new();
    for module in &config.requested_modules {
        if !entries.contains_key(module) {
            return Err(RunnerError::Message(format!(
                "unknown fixture module `{module}`"
            )));
        }
        if seen.insert(module.clone()) {
            selected.push(module.clone());
        }
    }
    Ok(selected)
}

pub(super) fn build_mirror(root: &Path, verbose: bool) -> Result<(), RunnerError> {
    let mut command = Command::new("deno");
    command.args([
        "run",
        "-A",
        "npm:typescript@7.0.2/tsc",
        "-p",
        "mirror/typescript",
    ]);
    let output = run_command(command, root, TOOL_TIMEOUT, verbose)?;
    require_success("mirror runtime build", output)
}

/// Compiles the whole fixtures crate once; a module whose file is missing afterwards failed.
pub(super) fn compile_fixtures(
    modules: &[String],
    binaries: &[String],
    root: &Path,
    rydshift: &Path,
    output_directory: &Path,
    verbose: bool,
) -> Result<FixtureCompilation, RunnerError> {
    for module in modules {
        let output_path = output_directory.join(format!("{module}.ts"));
        match fs::remove_file(&output_path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(RunnerError::io(
                    format!("failed to remove {}", output_path.display()),
                    error,
                ));
            }
        }
    }
    for binary in binaries {
        let output_path = output_directory.join("bin").join(format!("{binary}.ts"));
        match fs::remove_file(&output_path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(RunnerError::io(
                    format!("failed to remove {}", output_path.display()),
                    error,
                ));
            }
        }
    }
    let mut command = Command::new(rydshift);
    command
        .arg("build")
        .arg("--manifest-path")
        .arg("fixtures/Cargo.toml")
        .arg("--out")
        .arg(output_directory);
    let output = run_command(command, root, TOOL_TIMEOUT, verbose)?;
    let mut module_failures = BTreeMap::new();
    for module in modules {
        if output_directory.join(format!("{module}.ts")).is_file() {
            continue;
        }
        let marker = format!("fixtures/src/{module}.rs");
        let stderr = module_diagnostics(&output.stderr, &marker);
        module_failures.insert(
            module.clone(),
            CompileFailure {
                status: output.status,
                stdout: Vec::new(),
                stderr,
                timed_out: output.timed_out,
            },
        );
    }
    let mut binary_failures = BTreeMap::new();
    for binary in binaries {
        if output_directory
            .join("bin")
            .join(format!("{binary}.ts"))
            .is_file()
        {
            continue;
        }
        let marker = format!("fixtures/src/bin/{binary}.rs");
        let stderr = module_diagnostics(&output.stderr, &marker);
        binary_failures.insert(
            binary.clone(),
            CompileFailure {
                status: output.status,
                stdout: Vec::new(),
                stderr,
                timed_out: output.timed_out,
            },
        );
    }
    Ok(FixtureCompilation {
        modules: module_failures,
        binaries: binary_failures,
    })
}

/// The diagnostics in `stderr` that point into `file`, each with its message line.
fn module_diagnostics(stderr: &[u8], file: &str) -> Vec<u8> {
    let text = text(stderr);
    let mut selected = String::new();
    let mut current = String::new();
    let mut matches = false;
    for line in text.lines() {
        if line.starts_with("error") || line.starts_with("warning") {
            if matches {
                selected.push_str(&current);
            }
            current.clear();
            matches = false;
        }
        if line.contains(file) {
            matches = true;
        }
        current.push_str(line);
        current.push('\n');
    }
    if matches {
        selected.push_str(&current);
    }
    if selected.is_empty() {
        text.into_bytes()
    } else {
        selected.into_bytes()
    }
}

//! Compilation checks for programs that the compiler must reject.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use super::arguments::RunnerError;
use super::process::{TOOL_TIMEOUT, run_command, text};

const EXPECTED_ERROR: &str = "//~ ERROR ";

/// A program the compiler must reject: `fixtures/fail/<name>.rs`, whose `//~ ERROR <text>`
/// comments each name text the diagnostics must contain.
pub(super) struct RejectReport {
    pub(super) name: String,
    /// Why the compiler's response was wrong, or `None` when it rejected the program as
    /// expected.
    pub(super) problem: Option<String>,
}

/// Compiles each program in `fixtures/fail/` and checks that the compiler rejects it with the
/// expected diagnostics and writes no output.
pub(super) fn check_rejections(
    root: &Path,
    rydshift: &Path,
    verbose: bool,
) -> Result<Vec<RejectReport>, RunnerError> {
    let directory = root.join("fixtures/fail");
    let listing = fs::read_dir(&directory).map_err(|error| {
        RunnerError::io(format!("failed to list {}", directory.display()), error)
    })?;
    let mut programs = Vec::new();
    for entry in listing {
        let path = entry
            .map_err(|error| {
                RunnerError::io(format!("failed to list {}", directory.display()), error)
            })?
            .path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            programs.push(path);
        }
    }
    programs.sort();
    let output_root = root.join("target/rydshift-fail");
    let mut reports = Vec::new();
    for program in programs {
        let name = program
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let source = fs::read_to_string(&program).map_err(|error| {
            RunnerError::io(format!("failed to read {}", program.display()), error)
        })?;
        let expected: Vec<&str> = source
            .lines()
            .filter_map(|line| line.split_once(EXPECTED_ERROR).map(|(_, text)| text.trim()))
            .collect();
        let output_directory = output_root.join(&name);
        match fs::remove_dir_all(&output_directory) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(RunnerError::io(
                    format!("failed to remove {}", output_directory.display()),
                    error,
                ));
            }
        }
        let mut command = Command::new(rydshift);
        command
            .arg("compile")
            .arg(&program)
            .arg("--out")
            .arg(&output_directory);
        let output = run_command(command, root, TOOL_TIMEOUT, verbose)?;
        let stderr = text(&output.stderr);
        let problem = if expected.is_empty() {
            Some(format!("no `{EXPECTED_ERROR}` expectations"))
        } else if output.timed_out {
            Some("timed out".to_string())
        } else if output.status.success() {
            Some("compiled successfully".to_string())
        } else if output_directory.exists() {
            Some("wrote output despite errors".to_string())
        } else {
            let missing: Vec<&str> = expected
                .iter()
                .copied()
                .filter(|text| !stderr.contains(text))
                .collect();
            (!missing.is_empty()).then(|| format!("missing diagnostics: {}", missing.join("; ")))
        };
        reports.push(RejectReport { name, problem });
    }
    Ok(reports)
}

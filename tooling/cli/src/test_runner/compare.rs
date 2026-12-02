//! Native and generated runs of a fixture, and the comparison of what each side did.

pub(super) mod binary;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use rydshift_ir::plugin::conformance::PanicLocations;

use super::arguments::RunnerError;
use super::natives::{NativeKey, NativeRuns};
use super::process::{BackEnd, ProcessOutput, RUN_TIMEOUT, run_command, text};

/// What Rust prints after a panic's message when no backtrace was asked for.
const BACKTRACE_NOTE: &str =
    "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace";

pub(super) struct EntryReport {
    pub(super) name: String,
    pub(super) passed: bool,
    pub(super) detail: String,
    pub(super) full_detail: String,
}

impl EntryReport {
    fn new(name: &str, outcome: Result<(), String>, full_detail: String) -> Self {
        EntryReport {
            name: name.to_owned(),
            passed: outcome.is_ok(),
            detail: outcome.err().unwrap_or_else(|| "pass".to_owned()),
            full_detail,
        }
    }
}

fn first_difference(stream: &str, expected: &[u8], actual: &[u8]) -> String {
    let expected_lines: Vec<&[u8]> = expected.split(|byte| *byte == b'\n').collect();
    let actual_lines: Vec<&[u8]> = actual.split(|byte| *byte == b'\n').collect();
    let lines = expected_lines.len().max(actual_lines.len());
    for (line_number, line_index) in (1_usize..).zip(0..lines) {
        let expected_line = expected_lines.get(line_index).copied();
        let actual_line = actual_lines.get(line_index).copied();
        if expected_line != actual_line {
            return format!(
                "{stream} differs at line {line_number}: expected {:?}, actual {:?}",
                expected_line.map(text),
                actual_line.map(text)
            );
        }
    }
    format!("{stream} bytes differ")
}

fn run_detail(side: &str, process: &ProcessOutput) -> String {
    format!(
        "{side} {}{}\nstdout:\n{}\nstderr:\n{}",
        process.status,
        if process.timed_out {
            " (timed out)"
        } else {
            ""
        },
        text(&process.stdout),
        text(&process.stderr)
    )
}

/// One side of an entry's run: the process, and the panic message it left in its own file.
#[derive(Clone)]
pub(super) struct Outcome {
    pub(super) process: ProcessOutput,
    pub(super) panic: Option<Vec<u8>>,
}

impl Outcome {
    fn detail(&self, side: &str) -> String {
        format!(
            "{}\npanic: {:?}",
            run_detail(side, &self.process),
            self.panic.as_deref().map(text)
        )
    }
}

/// An entry passes when both sides wrote the same stdout and stderr, ended with the same exit
/// code, and panicked with the same message or not at all.
fn compare_entry(
    name: &str,
    native: &Outcome,
    generated: &Outcome,
    locations: PanicLocations,
) -> EntryReport {
    let native_panic = match locations {
        PanicLocations::Reported => native.panic.as_deref(),
        PanicLocations::Omitted => native.panic.as_deref().map(message_without_location),
    };
    let outcome = if native.process.timed_out || generated.process.timed_out {
        Err(format!(
            "timeout: native={}, generated={}",
            native.process.timed_out, generated.process.timed_out
        ))
    } else if native.process.stdout != generated.process.stdout {
        Err(first_difference(
            "stdout",
            &native.process.stdout,
            &generated.process.stdout,
        ))
    } else if native.process.status.code() != generated.process.status.code() {
        Err(format!(
            "outcome mismatch: native exit {:?}, generated exit {:?}",
            native.process.status.code(),
            generated.process.status.code()
        ))
    } else if native_panic != generated.panic.as_deref() {
        Err(format!(
            "panic mismatch: expected {:?}, actual {:?}",
            native_panic.map(text),
            generated.panic.as_deref().map(text)
        ))
    } else if native.process.stderr != generated.process.stderr {
        Err(first_difference(
            "stderr",
            &native.process.stderr,
            &generated.process.stderr,
        ))
    } else {
        Ok(())
    };
    EntryReport::new(
        name,
        outcome,
        format!(
            "{}\n{}",
            native.detail("native"),
            generated.detail("generated")
        ),
    )
}

fn message_without_location(report: &[u8]) -> &[u8] {
    let mut lines = report.splitn(2, |byte| *byte == b'\n');
    let _location = lines.next();
    match lines.next() {
        Some(message) => message,
        None => report,
    }
}

/// Runs the entries of one suite, natively through the probe and generated through the back end.
pub(super) struct EntryRunner<'run> {
    pub(super) root: &'run Path,
    pub(super) fixture_probe: &'run Path,
    pub(super) natives: &'run NativeRuns,
    pub(super) back_end: &'run BackEnd,
    pub(super) package: &'run str,
    /// The suite's generated modules.
    pub(super) output_directory: &'run Path,
    /// Where each side of an entry leaves its panic message.
    pub(super) panic_directory: &'run Path,
    /// What the back end runs the output of the suite's variant with.
    pub(super) conformance_arguments: &'run [std::ffi::OsString],
    /// Where what each entry does is written, for a suite no native run can show.
    pub(super) expected: Option<&'run Path>,
    pub(super) verbose: bool,
}

impl EntryRunner<'_> {
    fn panic_file(&self, module: &str, entry: &str, side: &str) -> Result<PathBuf, RunnerError> {
        let path = self
            .panic_directory
            .join(format!("{module}.{entry}.{side}"));
        match fs::remove_file(&path) {
            Ok(()) => Ok(path),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(path),
            Err(error) => Err(RunnerError::io(
                format!("failed to remove {}", path.display()),
                error,
            )),
        }
    }

    fn outcome(&self, command: Command, panic_file: &Path) -> Result<Outcome, RunnerError> {
        let process = run_command(command, self.root, RUN_TIMEOUT, self.verbose)?;
        let panic = match fs::read(panic_file) {
            Ok(message) => Some(message),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(RunnerError::io(
                    format!("failed to read {}", panic_file.display()),
                    error,
                ));
            }
        };
        Ok(Outcome { process, panic })
    }

    pub(super) fn run(&self, module: &str, entry: &str) -> Result<EntryReport, RunnerError> {
        let native = match self.expected {
            Some(directory) => super::expected::outcome(directory, module, entry)?,
            None => {
                let key = NativeKey::Entry {
                    package: self.package.to_owned(),
                    module: module.to_owned(),
                    entry: entry.to_owned(),
                };
                self.natives.outcome(key, || {
                    let native_panic = self.panic_file(module, entry, "native")?;
                    let mut native_command = Command::new(self.fixture_probe);
                    native_command
                        .args([self.package, module, entry])
                        .arg(&native_panic)
                        .env("RUST_BACKTRACE", "0");
                    self.outcome(native_command, &native_panic)
                })?
            }
        };
        let generated_panic = self.panic_file(module, entry, "generated")?;
        let description = &self.back_end.description;
        let mut generated_command = self.back_end.conformance("run-entry", self.root);
        generated_command
            .arg("--out")
            .arg(self.output_directory)
            .args(["--module", module])
            .arg("--file")
            .arg(
                description
                    .layout
                    .module_file(self.output_directory, module),
            )
            .args(["--entry", &description.entries.name(entry)])
            .arg("--panic-file")
            .arg(&generated_panic)
            .args(self.conformance_arguments);
        let generated = self.outcome(generated_command, &generated_panic)?;
        Ok(compare_entry(
            entry,
            &native,
            &generated,
            description.locations,
        ))
    }
}

#[cfg(test)]
mod tests {
    use rydshift_ir::plugin::conformance::PanicLocations;

    use super::super::process::finished;
    use super::{Outcome, compare_entry};

    fn outcome(code: i32, stdout: &str, stderr: &str, panic: Option<&str>) -> Outcome {
        Outcome {
            process: finished(code, stdout, stderr),
            panic: panic.map(|message| message.as_bytes().to_vec()),
        }
    }

    fn verdict(native: &Outcome, generated: &Outcome) -> String {
        compare_entry("main", native, generated, PanicLocations::Reported).detail
    }

    #[test]
    fn the_same_run_on_both_sides_passes() {
        let side = || outcome(0, "out\n", "err\n", None);
        assert!(compare_entry("main", &side(), &side(), PanicLocations::Reported).passed);
        let panicked = || outcome(101, "before\n", "", Some("boom"));
        assert!(compare_entry("main", &panicked(), &panicked(), PanicLocations::Reported).passed);
    }

    #[test]
    fn stderr_is_compared_when_nothing_else_differs() {
        assert_eq!(
            verdict(
                &outcome(0, "out\n", "warned\n", None),
                &outcome(0, "out\n", "", None)
            ),
            "stderr differs at line 1: expected Some(\"warned\"), actual Some(\"\")"
        );
    }

    #[test]
    fn a_panic_is_compared_by_its_message_and_an_empty_one_counts() {
        assert_eq!(
            verdict(
                &outcome(101, "", "", Some("")),
                &outcome(101, "", "", Some("boom"))
            ),
            "panic mismatch: expected Some(\"\"), actual Some(\"boom\")"
        );
        assert_eq!(
            verdict(&outcome(101, "", "", Some("")), &outcome(101, "", "", None)),
            "panic mismatch: expected Some(\"\"), actual None"
        );
    }

    #[test]
    fn a_side_that_ends_differently_fails_before_its_message_is_read() {
        assert_eq!(
            verdict(
                &outcome(101, "", "", Some("boom")),
                &outcome(1, "", "TypeError\n", None)
            ),
            "outcome mismatch: native exit Some(101), generated exit Some(1)"
        );
    }
}

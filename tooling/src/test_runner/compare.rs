//! Native and generated runs of a fixture, and the comparison of what each side did.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::arguments::RunnerError;
use super::layout::module_file;
use super::process::{ProcessOutput, RUN_TIMEOUT, run_command, text};

/// What Rust prints after a panic's message when no backtrace was asked for.
const BACKTRACE_NOTE: &str =
    "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace";
/// What the runtime's `Process` prints before a panic's message.
const GENERATED_PANIC_HEADER: &str = "\nthread 'main' panicked:\n";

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

fn camel_case(name: &str) -> String {
    let mut output = String::new();
    let mut uppercase = false;
    for character in name.chars() {
        if character == '_' {
            uppercase = true;
        } else if uppercase {
            output.extend(character.to_uppercase());
            uppercase = false;
        } else {
            output.push(character);
        }
    }
    output
}

/// The message of a native binary's panic: the lines between Rust's panic header and its
/// backtrace note. An empty message is a message.
fn native_panic(stderr: &[u8]) -> Result<String, String> {
    let output = text(stderr);
    let mut lines = output.lines();
    if !lines.any(|line| line.contains(" panicked at ")) {
        return Err(format!("native exit 101 had no panic header: {output}"));
    }
    Ok(lines
        .take_while(|line| *line != BACKTRACE_NOTE)
        .collect::<Vec<&str>>()
        .join("\n"))
}

/// The message of a generated binary's panic: what follows the header `Process` prints.
fn generated_panic(stderr: &[u8]) -> Result<String, String> {
    let output = text(stderr);
    let Some((_, message)) = output.split_once(GENERATED_PANIC_HEADER) else {
        return Err(format!("TypeScript exit 101 had no panic header: {output}"));
    };
    Ok(message.strip_suffix('\n').unwrap_or(message).to_owned())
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
struct Outcome {
    process: ProcessOutput,
    panic: Option<Vec<u8>>,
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
fn compare_entry(name: &str, native: &Outcome, generated: &Outcome) -> EntryReport {
    let outcome = if native.process.timed_out || generated.process.timed_out {
        Err(format!(
            "timeout: native={}, TypeScript={}",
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
            "outcome mismatch: native exit {:?}, TypeScript exit {:?}",
            native.process.status.code(),
            generated.process.status.code()
        ))
    } else if native.panic != generated.panic {
        Err(format!(
            "panic mismatch: expected {:?}, actual {:?}",
            native.panic.as_deref().map(text),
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
            generated.detail("TypeScript")
        ),
    )
}

pub(super) fn compare_binary(
    name: &str,
    native: &ProcessOutput,
    generated: &ProcessOutput,
) -> EntryReport {
    let outcome = if native.timed_out || generated.timed_out {
        Err(format!(
            "timeout: native={}, TypeScript={}",
            native.timed_out, generated.timed_out
        ))
    } else if native.stdout != generated.stdout {
        Err(first_difference(
            "stdout",
            &native.stdout,
            &generated.stdout,
        ))
    } else if native.status != generated.status {
        Err(format!(
            "exit status mismatch: native {}, TypeScript {}",
            native.status, generated.status
        ))
    } else if native.status.code() == Some(101) {
        match (
            native_panic(&native.stderr),
            generated_panic(&generated.stderr),
        ) {
            (Ok(expected), Ok(actual)) if expected == actual => Ok(()),
            (Ok(expected), Ok(actual)) => Err(format!(
                "panic mismatch: expected {expected:?}, actual {actual:?}"
            )),
            (Err(error), Ok(_)) | (Ok(_), Err(error)) => Err(error),
            (Err(first), Err(second)) => Err(format!("{first}; {second}")),
        }
    } else if native.stderr != generated.stderr {
        // A panic names its source location; every other stderr is the program's own output.
        Err(first_difference(
            "stderr",
            &native.stderr,
            &generated.stderr,
        ))
    } else {
        Ok(())
    };
    EntryReport::new(
        name,
        outcome,
        format!(
            "{}\n{}",
            run_detail("native", native),
            run_detail("TypeScript", generated)
        ),
    )
}

/// Runs the entries of one suite, natively through the probe and generated through the driver.
pub(super) struct EntryRunner<'run> {
    pub(super) root: &'run Path,
    pub(super) fixture_probe: &'run Path,
    pub(super) package: &'run str,
    /// The suite's generated modules.
    pub(super) output_directory: &'run Path,
    /// Where each side of an entry leaves its panic message.
    pub(super) panic_directory: &'run Path,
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
        let native_panic = self.panic_file(module, entry, "native")?;
        let mut native_command = Command::new(self.fixture_probe);
        native_command
            .args([self.package, module, entry])
            .arg(&native_panic)
            .env("RUST_BACKTRACE", "0");
        let native = self.outcome(native_command, &native_panic)?;
        let generated_panic = self.panic_file(module, entry, "generated")?;
        let mut generated_command = Command::new("deno");
        generated_command
            .args(["run", "-A", "tooling/fixture-driver.ts"])
            .arg(module_file(self.output_directory, module))
            .arg(camel_case(entry))
            .arg(&generated_panic);
        let generated = self.outcome(generated_command, &generated_panic)?;
        Ok(compare_entry(entry, &native, &generated))
    }
}

#[cfg(test)]
mod tests {
    use super::super::process::finished;
    use super::{Outcome, compare_binary, compare_entry, generated_panic, native_panic};

    fn outcome(code: i32, stdout: &str, stderr: &str, panic: Option<&str>) -> Outcome {
        Outcome {
            process: finished(code, stdout, stderr),
            panic: panic.map(|message| message.as_bytes().to_vec()),
        }
    }

    fn verdict(native: &Outcome, generated: &Outcome) -> String {
        compare_entry("main", native, generated).detail
    }

    #[test]
    fn the_same_run_on_both_sides_passes() {
        let side = || outcome(0, "out\n", "err\n", None);
        assert!(compare_entry("main", &side(), &side()).passed);
        let panicked = || outcome(101, "before\n", "", Some("boom"));
        assert!(compare_entry("main", &panicked(), &panicked()).passed);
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
            "outcome mismatch: native exit Some(101), TypeScript exit Some(1)"
        );
    }

    #[test]
    fn a_native_panic_message_lies_between_the_header_and_the_note() {
        let note = "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace";
        let stderr = format!(
            "before\n\nthread 'main' (1) panicked at src/main.rs:2:5:\nfirst\nnote: second\n{note}\n"
        );
        assert_eq!(
            native_panic(stderr.as_bytes()),
            Ok("first\nnote: second".to_owned())
        );
        let empty = format!("\nthread 'main' (1) panicked at src/main.rs:2:5:\n\n{note}\n");
        assert_eq!(native_panic(empty.as_bytes()), Ok(String::new()));
        assert!(native_panic(b"no header here\n").is_err());
    }

    #[test]
    fn a_generated_panic_message_follows_the_first_header() {
        assert_eq!(
            generated_panic(b"before\n\nthread 'main' panicked:\nit said panicked: twice\n"),
            Ok("it said panicked: twice".to_owned())
        );
        assert!(generated_panic(b"panicked: old form\n").is_err());
    }

    #[test]
    fn binaries_compare_panic_messages_and_otherwise_stderr() {
        let note = "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace";
        let native = finished(
            101,
            "",
            &format!("\nthread 'main' (1) panicked at src/bin/tool.rs:2:5:\nboom\n{note}\n"),
        );
        let generated = finished(101, "", "\nthread 'main' panicked:\nboom\n");
        assert!(compare_binary("tool", &native, &generated).passed);
        let quiet = finished(0, "", "");
        let noisy = finished(0, "", "Error: oops\n");
        assert!(!compare_binary("tool", &quiet, &noisy).passed);
    }
}

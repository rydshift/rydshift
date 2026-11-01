//! Native and generated runs of a fixture, and the comparison of what each side did.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::arguments::RunnerError;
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

/// What a process that aborts prints last, after the panic in a destructor during cleanup.
const ABORT_LINE: &str = "thread caused non-unwinding panic. aborting.";

/// Whether the process ended by `SIGABRT`, as Rust aborts.
fn aborted(process: &ProcessOutput) -> bool {
    use std::os::unix::process::ExitStatusExt;

    process.status.signal() == Some(6)
}

/// The messages of the panics before an abort, as the native side prints them: each header
/// names where it panicked, and a backtrace a nested panic forces follows some.
fn native_panics(stderr: &[u8]) -> Vec<String> {
    messages(&text(stderr), |line| line.contains(" panicked at "))
}

/// The messages of the panics before an abort, as the output reports them after `header`, and as
/// a thread of an island does, through Rust's own hook.
fn generated_panics(stderr: &[u8], header: &str) -> Vec<String> {
    let header = header.trim_matches('\n');
    // A spawned thread's report is headed by its own name, as Rust's is.
    messages(&text(stderr), |line| {
        line == header
            || line.contains(" panicked at ")
            || (line.starts_with("thread '") && line.ends_with("' panicked:"))
    })
}

/// The lines after each header up to a blank line, a note, a backtrace or the next header, and
/// the abort line when there is one.
fn messages(output: &str, header: impl Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut current: Option<Vec<&str>> = None;
    for line in output.lines() {
        let ends = line.is_empty()
            || line == BACKTRACE_NOTE
            || line.starts_with("stack backtrace:")
            || line == ABORT_LINE
            || header(line);
        if ends && let Some(lines) = current.take() {
            found.push(lines.join("\n"));
        }
        if header(line) {
            current = Some(Vec::new());
        } else if line == ABORT_LINE {
            found.push(ABORT_LINE.to_owned());
        } else if let Some(lines) = current.as_mut() {
            lines.push(line);
        }
    }
    found.extend(current.map(|lines| lines.join("\n")));
    found
}

/// The message of a generated binary's panic: what follows the output's `header`.
fn generated_panic(stderr: &[u8], header: &str) -> Result<String, String> {
    let output = text(stderr);
    let Some((_, message)) = output.split_once(header) else {
        return Err(format!("generated exit 101 had no panic header: {output}"));
    };
    // The note Rust writes after a process's first panic is no part of its message.
    let message = message
        .split_once(&format!("\n{BACKTRACE_NOTE}"))
        .map_or(message, |(before, _)| before);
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
fn compare_entry(name: &str, native: &Outcome, generated: &Outcome) -> EntryReport {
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
            generated.detail("generated")
        ),
    )
}

/// A binary passes when both sides wrote the same stdout, ended alike, and panicked with the same
/// message, which the output writes after `header`, or wrote the same stderr.
pub(super) fn compare_binary(
    name: &str,
    native: &ProcessOutput,
    generated: &ProcessOutput,
    header: &str,
) -> EntryReport {
    let outcome = if native.timed_out || generated.timed_out {
        Err(format!(
            "timeout: native={}, generated={}",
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
            "exit status mismatch: native {}, generated {}",
            native.status, generated.status
        ))
    } else if native.status.code() == Some(101) {
        match (
            native_panic(&native.stderr),
            generated_panic(&generated.stderr, header),
        ) {
            (Ok(expected), Ok(actual)) if expected == actual => Ok(()),
            (Ok(expected), Ok(actual)) => Err(format!(
                "panic mismatch: expected {expected:?}, actual {actual:?}"
            )),
            (Err(error), Ok(_)) | (Ok(_), Err(error)) => Err(error),
            (Err(first), Err(second)) => Err(format!("{first}; {second}")),
        }
    } else if aborted(native) {
        // An abort ends the panics that led to it: each names its source location, which only
        // the native side can, so their messages are compared, then the abort itself.
        let expected = native_panics(&native.stderr);
        let actual = generated_panics(&generated.stderr, header);
        if expected == actual {
            Ok(())
        } else {
            Err(format!(
                "abort mismatch: expected {expected:?}, actual {actual:?}"
            ))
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
            run_detail("generated", generated)
        ),
    )
}

/// Runs the entries of one suite, natively through the probe and generated through the back end.
pub(super) struct EntryRunner<'run> {
    pub(super) root: &'run Path,
    pub(super) fixture_probe: &'run Path,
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
                let native_panic = self.panic_file(module, entry, "native")?;
                let mut native_command = Command::new(self.fixture_probe);
                native_command
                    .args([self.package, module, entry])
                    .arg(&native_panic)
                    .env("RUST_BACKTRACE", "0");
                self.outcome(native_command, &native_panic)?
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
        Ok(compare_entry(entry, &native, &generated))
    }
}

#[cfg(test)]
mod tests {
    use super::super::process::finished;
    use super::{
        Outcome, compare_binary, compare_entry, generated_panic, generated_panics, native_panic,
        native_panics,
    };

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
            "outcome mismatch: native exit Some(101), generated exit Some(1)"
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

    /// What the TypeScript back end's output writes before a panic's message.
    const HEADER: &str = "\nthread 'main' panicked:\n";

    #[test]
    fn a_generated_panic_message_follows_the_first_header() {
        assert_eq!(
            generated_panic(
                b"before\n\nthread 'main' panicked:\nit said panicked: twice\n",
                HEADER
            ),
            Ok("it said panicked: twice".to_owned())
        );
        assert!(generated_panic(b"panicked: old form\n", HEADER).is_err());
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
        assert!(compare_binary("tool", &native, &generated, HEADER).passed);
        let quiet = finished(0, "", "");
        let noisy = finished(0, "", "Error: oops\n");
        assert!(!compare_binary("tool", &quiet, &noisy, HEADER).passed);
    }

    #[test]
    fn reads_the_panics_before_an_abort_from_either_side() {
        let native = "thread 'main' (7) panicked at src/main.rs:13:5:\nfirst\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\nthread 'main' (7) panicked at src/main.rs:5:26:\nsecond\nstack backtrace:\n   0: frame\n\nthread 'main' (7) panicked at library/core/src/panicking.rs:233:5:\npanic in a destructor during cleanup\nthread caused non-unwinding panic. aborting.\n";
        let generated = "\nthread 'main' panicked:\nfirst\n\nthread 'main' panicked:\nsecond\n\nthread 'main' panicked:\npanic in a destructor during cleanup\nthread caused non-unwinding panic. aborting.\n";
        let expected = vec![
            "first".to_owned(),
            "second".to_owned(),
            "panic in a destructor during cleanup".to_owned(),
            "thread caused non-unwinding panic. aborting.".to_owned(),
        ];
        assert_eq!(native_panics(native.as_bytes()), expected);
        assert_eq!(generated_panics(generated.as_bytes(), HEADER), expected);
    }
}

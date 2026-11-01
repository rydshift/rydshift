//! Comparison of native and generated binaries, including their panic reports.

use rydshift_ir::plugin::conformance::PanicLocations;

use super::{BACKTRACE_NOTE, EntryReport, first_difference, run_detail};
use crate::process::{ProcessOutput, text};

const ABORT_LINE: &str = "thread caused non-unwinding panic. aborting.";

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

fn reported_panic(stderr: &[u8]) -> Result<String, String> {
    let output = text(stderr);
    let mut lines = output.lines();
    let Some(header) = lines.find(|line| line.contains(" panicked at ")) else {
        return Err(format!("exit 101 had no panic header: {output}"));
    };
    let mut report = vec![without_thread_id(header)];
    report.extend(
        lines
            .take_while(|line| *line != BACKTRACE_NOTE)
            .map(str::to_owned),
    );
    Ok(report.join("\n"))
}

fn without_thread_id(header: &str) -> String {
    let Some((before, after)) = header.rsplit_once(" (") else {
        return header.to_owned();
    };
    let Some((identifier, report)) = after.split_once(") panicked at ") else {
        return header.to_owned();
    };
    if !identifier
        .chars()
        .all(|character| character.is_ascii_digit())
    {
        return header.to_owned();
    }
    format!("{before} panicked at {report}")
}

fn aborted(process: &ProcessOutput) -> bool {
    use std::os::unix::process::ExitStatusExt;

    process.status.signal() == Some(6)
}

fn native_panics(stderr: &[u8]) -> Vec<String> {
    messages(&text(stderr), |line| line.contains(" panicked at "))
}

fn generated_panics(stderr: &[u8], header: &str) -> Vec<String> {
    let header = header.trim_matches('\n');
    messages(&text(stderr), |line| {
        line == header
            || line.contains(" panicked at ")
            || (line.starts_with("thread '") && line.ends_with("' panicked:"))
    })
}

fn reported_panics(stderr: &[u8]) -> Vec<String> {
    reports(&text(stderr), |line| line.contains(" panicked at "))
}

fn reports(output: &str, header: impl Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut current: Option<Vec<String>> = None;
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
            current = Some(vec![without_thread_id(line)]);
        } else if line == ABORT_LINE {
            found.push(ABORT_LINE.to_owned());
        } else if let Some(lines) = current.as_mut() {
            lines.push(line.to_owned());
        }
    }
    found.extend(current.map(|lines| lines.join("\n")));
    found
}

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

fn generated_panic(stderr: &[u8], header: &str) -> Result<String, String> {
    let output = text(stderr);
    let Some((_, message)) = output.split_once(header) else {
        return Err(format!("generated exit 101 had no panic header: {output}"));
    };
    let message = message
        .split_once(&format!("\n{BACKTRACE_NOTE}"))
        .map_or(message, |(before, _)| before);
    Ok(message.strip_suffix('\n').unwrap_or(message).to_owned())
}

pub(crate) fn compare_binary(
    name: &str,
    native: &ProcessOutput,
    generated: &ProcessOutput,
    header: &str,
    locations: PanicLocations,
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
        let compared = match locations {
            PanicLocations::Reported => (
                reported_panic(&native.stderr),
                reported_panic(&generated.stderr),
            ),
            PanicLocations::Omitted => (
                native_panic(&native.stderr),
                generated_panic(&generated.stderr, header),
            ),
        };
        match compared {
            (Ok(expected), Ok(actual)) if expected == actual => Ok(()),
            (Ok(expected), Ok(actual)) => Err(format!(
                "panic mismatch: expected {expected:?}, actual {actual:?}"
            )),
            (Err(error), Ok(_)) | (Ok(_), Err(error)) => Err(error),
            (Err(first), Err(second)) => Err(format!("{first}; {second}")),
        }
    } else if aborted(native) {
        let (expected, actual) = match locations {
            PanicLocations::Reported => (
                reported_panics(&native.stderr),
                reported_panics(&generated.stderr),
            ),
            PanicLocations::Omitted => (
                native_panics(&native.stderr),
                generated_panics(&generated.stderr, header),
            ),
        };
        if expected == actual {
            Ok(())
        } else {
            Err(format!(
                "abort mismatch: expected {expected:?}, actual {actual:?}"
            ))
        }
    } else if native.stderr != generated.stderr {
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

#[cfg(test)]
mod tests {
    use rydshift_ir::plugin::conformance::PanicLocations;

    use super::{compare_binary, generated_panic, generated_panics, native_panic, native_panics};
    use crate::process::finished;

    const HEADER: &str = "\nthread 'main' panicked:\n";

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
        assert!(
            compare_binary("tool", &native, &generated, HEADER, PanicLocations::Omitted,).passed
        );
        let quiet = finished(0, "", "");
        let noisy = finished(0, "", "Error: oops\n");
        assert!(!compare_binary("tool", &quiet, &noisy, HEADER, PanicLocations::Omitted,).passed);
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

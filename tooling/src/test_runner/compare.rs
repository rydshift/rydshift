//! Native and TypeScript fixture execution and result comparison.

use std::path::Path;
use std::process::Command;

use super::arguments::RunnerError;
use super::process::{ProcessOutput, RUN_TIMEOUT, run_command, text};

pub(super) struct EntryReport {
    pub(super) name: String,
    pub(super) passed: bool,
    pub(super) detail: String,
    pub(super) full_detail: String,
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

fn native_panic(stderr: &[u8]) -> Result<String, String> {
    let output = text(stderr);
    let lines: Vec<&str> = output.lines().collect();
    let Some(header) = lines.iter().position(|line| line.contains(" panicked at ")) else {
        return Err(format!("native exit 101 had no panic header: {output}"));
    };
    let message = lines[header + 1..]
        .iter()
        .take_while(|line| !line.starts_with("note: run with `RUST_BACKTRACE="))
        .copied()
        .collect::<Vec<&str>>()
        .join("\n");
    if message.is_empty() {
        Err(format!("native exit 101 had no panic message: {output}"))
    } else {
        Ok(message)
    }
}

fn typescript_panic(stderr: &[u8]) -> Result<String, String> {
    let output = text(stderr);
    let message = if let Some((_, message)) = output.rsplit_once("panicked: ") {
        message
    } else if let Some((_, message)) = output.rsplit_once("panicked:\n") {
        message
    } else {
        return Err(format!(
            "TypeScript exit 101 had malformed stderr: {output}"
        ));
    };
    Ok(match message.strip_suffix('\n') {
        Some(without_newline) => without_newline.to_owned(),
        None => message.to_owned(),
    })
}

fn stdout_difference(expected: &[u8], actual: &[u8]) -> String {
    let expected_lines: Vec<&[u8]> = expected.split(|byte| *byte == b'\n').collect();
    let actual_lines: Vec<&[u8]> = actual.split(|byte| *byte == b'\n').collect();
    for line_index in 0..expected_lines.len().max(actual_lines.len()) {
        let expected_line = expected_lines.get(line_index).copied();
        let actual_line = actual_lines.get(line_index).copied();
        if expected_line != actual_line {
            return format!(
                "stdout differs at line {}: expected {:?}, actual {:?}",
                line_index + 1,
                expected_line.map(text),
                actual_line.map(text)
            );
        }
    }
    "stdout bytes differ".to_owned()
}

fn compare_entry(name: &str, native: ProcessOutput, typescript: ProcessOutput) -> EntryReport {
    let full_detail = format!(
        "native {}{}\nstdout:\n{}\nstderr:\n{}\nTypeScript {}{}\nstdout:\n{}\nstderr:\n{}",
        native.status,
        if native.timed_out { " (timed out)" } else { "" },
        text(&native.stdout),
        text(&native.stderr),
        typescript.status,
        if typescript.timed_out {
            " (timed out)"
        } else {
            ""
        },
        text(&typescript.stdout),
        text(&typescript.stderr)
    );
    let outcome = if native.timed_out || typescript.timed_out {
        Err(format!(
            "timeout: native={}, TypeScript={}",
            native.timed_out, typescript.timed_out
        ))
    } else if native.stdout != typescript.stdout {
        Err(stdout_difference(&native.stdout, &typescript.stdout))
    } else {
        match (native.status.code(), typescript.status.code()) {
            (Some(0), Some(0)) => Ok(()),
            (Some(101), Some(101)) => match (
                native_panic(&native.stderr),
                typescript_panic(&typescript.stderr),
            ) {
                (Ok(expected), Ok(actual)) if expected == actual => Ok(()),
                (Ok(expected), Ok(actual)) => Err(format!(
                    "panic mismatch: expected {expected:?}, actual {actual:?}"
                )),
                (Err(error), Ok(_)) | (Ok(_), Err(error)) => Err(error),
                (Err(first), Err(second)) => Err(format!("{first}; {second}")),
            },
            (native_code, typescript_code) => Err(format!(
                "outcome mismatch: native exit {native_code:?}, TypeScript exit {typescript_code:?}"
            )),
        }
    };
    match outcome {
        Ok(()) => EntryReport {
            name: name.to_owned(),
            passed: true,
            detail: "pass".to_owned(),
            full_detail,
        },
        Err(detail) => EntryReport {
            name: name.to_owned(),
            passed: false,
            detail,
            full_detail,
        },
    }
}

pub(super) fn compare_binary(
    name: &str,
    native: ProcessOutput,
    typescript: ProcessOutput,
) -> EntryReport {
    let full_detail = format!(
        "native {}{}\nstdout:\n{}\nstderr:\n{}\nTypeScript {}{}\nstdout:\n{}\nstderr:\n{}",
        native.status,
        if native.timed_out { " (timed out)" } else { "" },
        text(&native.stdout),
        text(&native.stderr),
        typescript.status,
        if typescript.timed_out {
            " (timed out)"
        } else {
            ""
        },
        text(&typescript.stdout),
        text(&typescript.stderr)
    );
    let outcome = if native.timed_out || typescript.timed_out {
        Err(format!(
            "timeout: native={}, TypeScript={}",
            native.timed_out, typescript.timed_out
        ))
    } else if native.stdout != typescript.stdout {
        Err(stdout_difference(&native.stdout, &typescript.stdout))
    } else if native.status != typescript.status {
        Err(format!(
            "exit status mismatch: native {}, TypeScript {}",
            native.status, typescript.status
        ))
    } else if native.status.code() == Some(101) {
        match (
            native_panic(&native.stderr),
            typescript_panic(&typescript.stderr),
        ) {
            (Ok(expected), Ok(actual)) if expected == actual => Ok(()),
            (Ok(expected), Ok(actual)) => Err(format!(
                "panic mismatch: expected {expected:?}, actual {actual:?}"
            )),
            (Err(error), Ok(_)) | (Ok(_), Err(error)) => Err(error),
            (Err(first), Err(second)) => Err(format!("{first}; {second}")),
        }
    } else if native.stderr != typescript.stderr {
        // A panic names its source location; every other stderr is the program's own output.
        Err(format!(
            "stderr mismatch: native {:?}, TypeScript {:?}",
            text(&native.stderr),
            text(&typescript.stderr)
        ))
    } else {
        Ok(())
    };
    match outcome {
        Ok(()) => EntryReport {
            name: name.to_owned(),
            passed: true,
            detail: "pass".to_owned(),
            full_detail,
        },
        Err(detail) => EntryReport {
            name: name.to_owned(),
            passed: false,
            detail,
            full_detail,
        },
    }
}

pub(super) fn run_entry(
    module: &str,
    entry: &str,
    root: &Path,
    fixture_probe: &Path,
    verbose: bool,
) -> Result<EntryReport, RunnerError> {
    let mut native_command = Command::new(fixture_probe);
    native_command
        .args([module, entry])
        .env("RUST_BACKTRACE", "0");
    let native = run_command(native_command, root, RUN_TIMEOUT, verbose)?;
    let module_path = format!("target/rydshift-fixtures/{module}.ts");
    let export_name = camel_case(entry);
    let mut typescript_command = Command::new("deno");
    typescript_command.args([
        "run",
        "-A",
        "tooling/fixture-driver.ts",
        &module_path,
        &export_name,
    ]);
    let typescript = run_command(typescript_command, root, RUN_TIMEOUT, verbose)?;
    Ok(compare_entry(entry, native, typescript))
}

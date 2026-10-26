//! A run of a program compiled from the output, as the process the runner compares with Rust's:
//! this process becomes the program's, so what it writes, how it ends, and ending it when it
//! runs too long are the program's own.

use std::process::Command;

use rydshift_ir::plugin::conformance::{Arguments, required};

use super::build_directory;
use super::check::ENTRIES;

/// Becomes the process `command` runs.
#[cfg(unix)]
fn become_process(mut command: Command) -> Result<(), String> {
    use std::os::unix::process::CommandExt;
    let error = command.exec();
    Err(format!("cannot run {command:?}: {error}"))
}

/// Runs `command` to its end, as this process: what it writes is inherited, and its status is
/// this process's.
#[cfg(not(unix))]
fn become_process(mut command: Command) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|error| format!("cannot run {command:?}: {error}"))?;
    std::process::exit(status.code().unwrap_or(1))
}

/// Runs one entry of a module through the program of the output's entries, which writes the
/// message of a panic that ends it to the panic file.
pub(super) fn entry(arguments: &Arguments) -> Result<(), String> {
    let out = required(arguments.out.as_deref(), "--out")?;
    let module = required(arguments.module.as_deref(), "--module")?;
    let entry = required(arguments.entry.as_deref(), "--entry")?;
    let panic_file = required(arguments.panic_file.as_deref(), "--panic-file")?;
    let mut command = Command::new(build_directory(out).join(ENTRIES));
    command.arg(module).arg(entry).arg(panic_file);
    become_process(command)
}

/// Runs a binary of the output, whose `main` ends the process as Rust's does.
pub(super) fn binary(arguments: &Arguments) -> Result<(), String> {
    let out = required(arguments.out.as_deref(), "--out")?;
    let [binary] = arguments.binaries.as_slice() else {
        return Err("run-binary runs one --binary".to_owned());
    };
    become_process(Command::new(build_directory(out).join("bin").join(binary)))
}

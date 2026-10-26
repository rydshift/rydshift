//! A run of the output under Deno, as the process the runner compares with Rust's: this process
//! becomes Deno's, so what it writes, how it ends, and ending it when it runs too long are
//! Deno's own.

use std::path::Path;
use std::process::Command;

use super::packages::import_map;
use super::{Arguments, SUPPORT};

/// An option for output whose modules name one another by other than their files, which Deno
/// resolves only with sloppy imports.
pub(super) const SLOPPY_IMPORTS: &str = "sloppy-imports";

/// Deno, to run what `arguments` names with the import map and resolution the build needs.
fn deno(arguments: &Arguments) -> Result<Command, String> {
    let root = arguments.root()?;
    let mut command = Command::new("deno");
    command.current_dir(root).args(["run", "-A"]);
    if let Some(map) = import_map(arguments, &root.join(SUPPORT))? {
        command.arg("--import-map").arg(map);
    }
    if arguments
        .options
        .iter()
        .any(|option| option == SLOPPY_IMPORTS)
    {
        command.arg("--sloppy-imports");
    }
    Ok(command)
}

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

fn required<'value, T: ?Sized>(value: Option<&'value T>, name: &str) -> Result<&'value T, String> {
    value.ok_or_else(|| format!("{name} is required"))
}

/// Runs one entry of a module through the fixture driver, which writes the message of a panic
/// that ends it to the panic file.
pub(super) fn entry(arguments: &Arguments) -> Result<(), String> {
    let root = arguments.root()?;
    let file: &Path = required(arguments.file.as_deref(), "--file")?;
    let entry = required(arguments.entry.as_deref(), "--entry")?;
    let panic_file: &Path = required(arguments.panic_file.as_deref(), "--panic-file")?;
    let mut command = deno(arguments)?;
    command
        .arg(root.join(SUPPORT).join("driver.ts"))
        .arg(file)
        .arg(entry)
        .arg(panic_file);
    become_process(command)
}

/// Runs a binary's root module, which runs its `main`.
pub(super) fn binary(arguments: &Arguments) -> Result<(), String> {
    let file: &Path = required(arguments.file.as_deref(), "--file")?;
    let mut command = deno(arguments)?;
    command.arg(file);
    become_process(command)
}

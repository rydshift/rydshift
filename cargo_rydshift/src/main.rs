//! `cargo rydshift`: the launcher of the Rydshift driver, on a stable toolchain. It installs the
//! nightly the driver is built against where it is missing, installs the driver, and runs it
//! with what finds that toolchain's compiler, which a stable `cargo` does not give it.

mod driver;
mod toolchain;

use std::process::ExitCode;

const USAGE: &str = "usage:
  cargo rydshift build [--manifest-path <Cargo.toml>] [-p <package>] [--target-dir <dir>]
                       [--backend <name>] [--islands] --out <dir>
  cargo rydshift compile --backend <name> [--bin] [--islands] <file.rs> --out <dir>
  cargo rydshift package [--manifest-path <Cargo.toml>] [-p <package>] [--target-dir <dir>]
                         [--backend <name>] [--islands] --name <name> [--specifier <specifier>]
                         --out <dir>

  Each runs the driver; `rydshift-driver` without arguments says what each does.";

/// The commands the driver runs.
const COMMANDS: [&str; 3] = ["build", "compile", "package"];

fn main() -> ExitCode {
    let mut arguments: Vec<String> = std::env::args().skip(1).collect();
    // Cargo runs a subcommand as `cargo-rydshift rydshift <arguments>`.
    if arguments.first().is_some_and(|first| first == "rydshift") {
        arguments.remove(0);
    }
    let Some(command) = arguments.first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if !COMMANDS.contains(&command.as_str()) {
        eprintln!("error: unknown command `{command}`\n\n{USAGE}");
        return ExitCode::from(2);
    }
    match toolchain::ensure().and_then(|sysroot| driver::run(&sysroot, &arguments)) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

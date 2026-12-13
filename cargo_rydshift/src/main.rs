//! `cargo rydshift`: the launcher of the Rydshift driver, on a stable toolchain. It installs the
//! nightly the driver is built against where it is missing, installs the driver, and runs it
//! with what finds that toolchain's compiler, which a stable `cargo` does not give it.

mod driver;
mod install;
mod toolchain;

use std::process::ExitCode;

const USAGE: &str = "usage:
  cargo rydshift build [--manifest-path <Cargo.toml>] [-p <package> | --workspace [--exclude <package>]...]
                       [--target-dir <dir>] [--backend <name>] [--islands] [--out <dir>]
  cargo rydshift compile --backend <name> [--bin] [--islands] <file.rs> --out <dir>
  cargo rydshift package [--manifest-path <Cargo.toml>] [-p <package>] [--target-dir <dir>]
                         [--backend <name>] [--islands] --name <name> [--specifier <specifier>]
                         [--out <dir>]
  cargo rydshift island-toolchain --backend <name> --out <file.json>
  cargo rydshift install <crate> [--version <version> | --path <dir>]
  cargo rydshift replay <file>

  `build` and `package` write under the target directory, in rydshift/<backend> and
  rydshift/package/<backend>, without --out, and `build --workspace` in
  rydshift/workspace/<backend>/<package>. `build`, `compile`, `package`,
  `island-toolchain` and `replay` run the driver; `rydshift-driver`
  without arguments says what each does. `install` builds a back end's plugin with the driver's toolchain and lists
  it under RYDSHIFT_HOME, refusing one built against another rydshift_ir.";

/// The commands the driver runs.
const COMMANDS: [&str; 5] = ["build", "compile", "package", "island-toolchain", "replay"];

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
    let ran = match command.as_str() {
        "install" => toolchain::ensure()
            .and_then(|_| install::install(arguments.get(1..).unwrap_or_default()))
            .map(|()| ExitCode::SUCCESS),
        known if COMMANDS.contains(&known) => {
            toolchain::ensure().and_then(|sysroot| driver::run(&sysroot, &arguments))
        }
        other => {
            eprintln!("error: unknown command `{other}`\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match ran {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

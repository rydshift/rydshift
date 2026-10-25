//! Command line, cargo integration and rustc callbacks.

mod back_end;
mod build;
mod callbacks;
mod config;
mod dependencies;
mod freshness;
mod island;
mod link;
mod packaging;
mod registry;
mod tool;
mod toolchain;
pub(super) mod wrapper;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rydshift_typescript::Wasm;

pub const USAGE: &str = "usage:
  rydshift-driver build [--manifest-path <Cargo.toml>] [-p <package>] [--target-dir <dir>]
                        [--wasm] --out <dir>
      Compile a package's library and binaries. The library becomes one TypeScript module per
      Rust module under <dir>; each binary goes under <dir>/bin/ and runs its `main` when loaded.
      What they reach of each dependency goes under <dir>/deps/<crate>-<version>/, unless the
      registry has a published translation of it. Settings come from rydshift.toml beside the
      package manifest or at the workspace root.
  rydshift-driver compile [--bin] [--wasm] <file.rs> --out <dir>
      Compile a single file as a library crate, or as a binary with --bin.
  rydshift-driver package [--manifest-path <Cargo.toml>] [-p <package>] [--target-dir <dir>]
                          [--wasm] --name <@scope/name> [--specifier <specifier>] --out <dir>
      Compile a package's library, every item of it that can be translated, into a package to
      publish to JSR as <name>, with its jsr.json and the entry to add to the registry. Code
      imports it by <specifier>, `jsr:<name>@<version>` by default. Every dependency it uses
      must be published first.

  --wasm opts in to WebAssembly for code TypeScript cannot express, like `wasm = true` in
  rydshift.toml. Without it such code is an error.";

/// Where the wrapper writes output; set by `rydshift build` for the cargo-run wrapper.
const OUT_ENV: &str = "RYDSHIFT_OUT";
/// The package the wrapper translates; other crates are compiled normally.
const PACKAGE_ENV: &str = "RYDSHIFT_PACKAGE";
/// Set for the wrapper when the build opted in to WebAssembly.
const WASM_ENV: &str = "RYDSHIFT_WASM";
/// Where the wrapper keeps the manifest of each crate that has an island, for the build of
/// the islands that follows the analysis.
const MANIFESTS_ENV: &str = "RYDSHIFT_ISLAND_MANIFESTS";
/// Where the manifests of the islands the wrapper compiles are; set for the cargo run that
/// builds one.
const ISLAND_ENV: &str = "RYDSHIFT_ISLAND";
/// What `[island]` sets aside, for the wrapper, as JSON.
const ISLANDS_ENV: &str = "RYDSHIFT_ISLANDS";
/// What `[translation]` decides, for the wrapper, as JSON.
const TRANSLATION_ENV: &str = "RYDSHIFT_TRANSLATION";
/// Where the wrapper keeps the IR of each crate, which the crates that depend on it link.
const LINKS_ENV: &str = "RYDSHIFT_LINKS";
/// Where each crate of the package says which items of its dependencies it reaches.
const REACH_ENV: &str = "RYDSHIFT_REACH";
/// Where the library a build packages says which of its items the package does not have.
const PACKAGED_ENV: &str = "RYDSHIFT_PACKAGED";

/// What a single file is compiled as.
#[derive(Clone, Copy)]
pub enum CrateKind {
    Library,
    Binary,
}

pub enum Command {
    Build {
        manifest_path: Option<PathBuf>,
        package: Option<String>,
        target_dir: Option<PathBuf>,
        wasm: Wasm,
        out: PathBuf,
    },
    Compile {
        file: PathBuf,
        kind: CrateKind,
        wasm: Wasm,
        out: PathBuf,
    },
    Package {
        manifest_path: Option<PathBuf>,
        package: Option<String>,
        target_dir: Option<PathBuf>,
        wasm: Wasm,
        out: PathBuf,
        name: String,
        specifier: Option<String>,
    },
}

impl Command {
    pub fn parse(args: &[String]) -> Result<Command, String> {
        let mut rest = args.iter().skip(1);
        let subcommand = rest.next().ok_or("missing command")?;
        let mut manifest_path = None;
        let mut package = None;
        let mut target_dir = None;
        let mut out = None;
        let mut file = None;
        let mut kind = CrateKind::Library;
        let mut wasm = Wasm::Disabled;
        let mut name = None;
        let mut specifier = None;
        while let Some(argument) = rest.next() {
            match argument.as_str() {
                "--manifest-path" => {
                    manifest_path = Some(PathBuf::from(
                        rest.next().ok_or("--manifest-path needs a value")?,
                    ))
                }
                "-p" | "--package" => {
                    package = Some(rest.next().ok_or("--package needs a value")?.clone())
                }
                "--target-dir" => {
                    target_dir = Some(PathBuf::from(
                        rest.next().ok_or("--target-dir needs a value")?,
                    ))
                }
                "--out" => out = Some(PathBuf::from(rest.next().ok_or("--out needs a value")?)),
                "--bin" => kind = CrateKind::Binary,
                "--name" => name = Some(rest.next().ok_or("--name needs a value")?.clone()),
                "--specifier" => {
                    specifier = Some(rest.next().ok_or("--specifier needs a value")?.clone())
                }
                "--wasm" => wasm = Wasm::Enabled,
                other if other.starts_with('-') => return Err(format!("unknown option `{other}`")),
                other => {
                    if file.replace(PathBuf::from(other)).is_some() {
                        return Err("more than one input file".to_string());
                    }
                }
            }
        }
        let out = out.ok_or("--out is required")?;
        match subcommand.as_str() {
            "build" => Ok(Command::Build {
                manifest_path,
                package,
                target_dir,
                wasm,
                out,
            }),
            "compile" => Ok(Command::Compile {
                file: file.ok_or("missing input file")?,
                kind,
                wasm,
                out,
            }),
            "package" => Ok(Command::Package {
                manifest_path,
                package,
                target_dir,
                wasm,
                out,
                name: name.ok_or("--name is required")?,
                specifier,
            }),
            other => Err(format!("unknown command `{other}`")),
        }
    }

    pub fn run(self) -> ExitCode {
        match self {
            Command::Build {
                manifest_path,
                package,
                target_dir,
                wasm,
                out,
            } => reported(build::build(
                &build::Selection {
                    manifest_path: manifest_path.as_deref(),
                    package: package.as_deref(),
                    target_dir: target_dir.as_deref(),
                },
                wasm,
                &out,
                &build::Purpose::Generate,
            )),
            Command::Compile {
                file,
                kind,
                wasm,
                out,
            } => wrapper::compile_file(&file, kind, wasm, &out),
            Command::Package {
                manifest_path,
                package,
                target_dir,
                wasm,
                out,
                name,
                specifier,
            } => reported(build::build(
                &build::Selection {
                    manifest_path: manifest_path.as_deref(),
                    package: package.as_deref(),
                    target_dir: target_dir.as_deref(),
                },
                wasm,
                &out,
                &build::Purpose::Package { name, specifier },
            )),
        }
    }
}

/// The exit code of a build, with what stopped it reported.
fn reported(built: Result<ExitCode, String>) -> ExitCode {
    match built {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

pub fn is_rustc_path(program: &str) -> bool {
    Path::new(program)
        .file_stem()
        .is_some_and(|stem| stem == "rustc")
}

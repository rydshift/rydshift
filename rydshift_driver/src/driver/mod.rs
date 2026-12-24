//! Command line, cargo integration and rustc callbacks.

mod back_end;
mod build;
mod callbacks;
mod config;
mod dependencies;
mod freshness;
mod handed_on;
mod injected;
mod island;
mod jobs;
mod kept;
mod link;
mod messages;
mod metadata;
mod packaging;
mod published_addresses;
mod registry;
mod resume;
mod roles;
mod tool;
mod toolchain;
mod unnamed;
pub(super) mod wrapper;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use metadata::Packages;
use rydshift_ir::plugin::Islands;

pub const USAGE: &str = "usage:
  rydshift-driver build [--manifest-path <Cargo.toml>] [-p <package> | --workspace [--exclude <package>]...]
                        [--target-dir <dir>] [--backend <name>] [--islands] [--out <dir>]
      Compile a package's library and binaries with a back end, the one named or the one
      rydshift.toml names, into <dir>, by default <target dir>/rydshift/<backend>. What they reach of each dependency is generated with them, unless
      the registry has a published translation of it. With --workspace, every package of the
      workspace that has a library or a binary and is not excluded is compiled, each into
      <dir>/<package>, by default <target dir>/rydshift/workspace/<backend>/<package>, as a build
      of it alone compiles it, and they share each dependency they have with the same features.
      Settings come from rydshift.toml beside the package manifest or at the workspace root.
  rydshift-driver compile --backend <name> [--bin] [--islands] <file.rs> --out <dir>
      Compile a single file as a library crate, or as a binary with --bin.
  rydshift-driver package [--manifest-path <Cargo.toml>] [-p <package>] [--target-dir <dir>]
                          [--backend <name>] [--islands] --name <name> [--specifier <specifier>]
                          [--out <dir>]
      Compile a package's library, every item of it that can be translated, into a package in
      <dir>, by default <target dir>/rydshift/package/<backend>, to publish to the output language's registry as <name>, with what describes it there and the
      entry to add to rydshift's registry. Code imports it by <specifier>, or by what the back
      end says. Every dependency it uses must be published first.
  rydshift-driver replay <file>
      Run the analysis of one crate again as a build ran it, from the file the build kept of it
      in the directory RYDSHIFT_KEEP_RUNS named.

  --islands opts in to islands, compiled by rustc, for code the output language cannot express,
  like `islands = true` in rydshift.toml. Without it such code is an error.";

/// Where the wrapper writes output; set by `rydshift build` for the cargo-run wrapper.
const OUT_ENV: &str = "RYDSHIFT_OUT";
/// The package the wrapper translates the crates of; its dependencies are analysed for it.
const PACKAGE_ENV: &str = "RYDSHIFT_PACKAGE";
/// Set for the wrapper when the build opted in to islands.
const OPT_IN_ENV: &str = "RYDSHIFT_OPT_IN";
/// Where the wrapper keeps the manifest of each crate that has an island, for the build of
/// the islands that follows the analysis.
const MANIFESTS_ENV: &str = "RYDSHIFT_ISLAND_MANIFESTS";
/// Where the manifests of the islands the wrapper compiles are; set for the cargo run that
/// builds one.
const ISLAND_ENV: &str = "RYDSHIFT_ISLAND";
/// The binary whose island is a crate type cargo cannot be asked for, as JSON; set for the
/// cargo run that builds its island, whose session compiles the binary as that type.
const BINARY_ENV: &str = "RYDSHIFT_ISLAND_BINARY";
/// What `[island]` sets aside, for the wrapper, as JSON.
const ISLANDS_ENV: &str = "RYDSHIFT_ISLANDS";
/// What `[translation]` decides, for the wrapper, as JSON.
const TRANSLATION_ENV: &str = "RYDSHIFT_TRANSLATION";
/// Where the wrapper keeps the IR of each crate, which the crates that depend on it link.
const LINKS_ENV: &str = "RYDSHIFT_LINKS";
/// Where each crate of the package says which items of its dependencies it reaches.
const REACH_ENV: &str = "RYDSHIFT_REACH";
/// Where the build says what the package's crates are told the program decides.
const TOLD_ENV: &str = "RYDSHIFT_TOLD";
/// The dependencies the build generates from their source whatever published translation the
/// registry has of them, each as `build::sourced` names it, by spaces.
const SOURCED_ENV: &str = "RYDSHIFT_SOURCED";
/// Where the library a build packages says which of its items the package does not have.
const PACKAGED_ENV: &str = "RYDSHIFT_PACKAGED";
/// What that library is published as.
const PUBLISHED_ENV: &str = "RYDSHIFT_PUBLISHED";

/// What a single file is compiled as.
#[derive(Clone, Copy)]
pub enum CrateKind {
    Library,
    Binary,
}

pub enum Command {
    Build {
        manifest_path: Option<PathBuf>,
        packages: Packages,
        target_dir: Option<PathBuf>,
        back_end: Option<String>,
        islands: Islands,
        /// Where it writes, or where `build::Purpose` says under `<target dir>/rydshift`.
        out: Option<PathBuf>,
    },
    Compile {
        file: PathBuf,
        kind: CrateKind,
        back_end: String,
        islands: Islands,
        out: PathBuf,
    },
    Package {
        manifest_path: Option<PathBuf>,
        package: Option<String>,
        target_dir: Option<PathBuf>,
        back_end: Option<String>,
        islands: Islands,
        /// Where it writes, or `<target dir>/rydshift/package/<back end>`.
        out: Option<PathBuf>,
        name: String,
        specifier: Option<String>,
    },
    /// What a back end's islands are compiled with, written as JSON to `out`.
    IslandToolchain { back_end: String, out: PathBuf },
    /// The run of the wrapper kept in `file`, run again.
    Replay { file: PathBuf },
}

impl Command {
    pub fn parse(args: &[String]) -> Result<Command, String> {
        let mut rest = args.iter().skip(1);
        let subcommand = rest.next().ok_or("missing command")?;
        let mut manifest_path = None;
        let mut package = None;
        let mut workspace = false;
        let mut excluded = Vec::new();
        let mut target_dir = None;
        let mut out = None;
        let mut file = None;
        let mut kind = CrateKind::Library;
        let mut islands = Islands::Disabled;
        let mut back_end = None;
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
                "--workspace" => workspace = true,
                "--exclude" => excluded.push(rest.next().ok_or("--exclude needs a value")?.clone()),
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
                "--islands" => islands = Islands::Enabled,
                "--backend" => {
                    back_end = Some(rest.next().ok_or("--backend needs a value")?.clone())
                }
                other if other.starts_with('-') => return Err(format!("unknown option `{other}`")),
                other => {
                    if file.replace(PathBuf::from(other)).is_some() {
                        return Err("more than one input file".to_string());
                    }
                }
            }
        }
        if workspace && subcommand != "build" {
            return Err("--workspace is an option of `build`".to_string());
        }
        if workspace && package.is_some() {
            return Err("--workspace builds every package, and --package names one".to_string());
        }
        if !workspace && !excluded.is_empty() {
            return Err("--exclude leaves a package out of --workspace".to_string());
        }
        // A single file has no target directory to write under.
        let required = |out: Option<PathBuf>| out.ok_or("--out is required");
        match subcommand.as_str() {
            "build" => Ok(Command::Build {
                manifest_path,
                packages: if workspace {
                    Packages::Workspace { excluded }
                } else {
                    Packages::One(package)
                },
                target_dir,
                back_end,
                islands,
                out,
            }),
            "compile" => Ok(Command::Compile {
                file: file.ok_or("missing input file")?,
                kind,
                back_end: back_end.ok_or("--backend is required")?,
                islands,
                out: required(out)?,
            }),
            "package" => Ok(Command::Package {
                manifest_path,
                package,
                target_dir,
                back_end,
                islands,
                out,
                name: name.ok_or("--name is required")?,
                specifier,
            }),
            "island-toolchain" => Ok(Command::IslandToolchain {
                back_end: back_end.ok_or("--backend is required")?,
                out: required(out)?,
            }),
            "replay" => Ok(Command::Replay {
                file: file.ok_or("missing kept run")?,
            }),
            other => Err(format!("unknown command `{other}`")),
        }
    }

    pub fn run(self) -> ExitCode {
        match self {
            Command::Build {
                manifest_path,
                packages,
                target_dir,
                back_end,
                islands,
                out,
            } => reported(build::build(
                &build::Selection {
                    manifest_path: manifest_path.as_deref(),
                    packages,
                    target_dir: target_dir.as_deref(),
                },
                &build::Generation {
                    back_end: back_end.as_deref(),
                    islands,
                },
                out.as_deref(),
                &build::Purpose::Generate,
            )),
            Command::Compile {
                file,
                kind,
                back_end,
                islands,
                out,
            } => wrapper::compile_file(&file, kind, &back_end, islands, &out),
            Command::Package {
                manifest_path,
                package,
                target_dir,
                back_end,
                islands,
                out,
                name,
                specifier,
            } => reported(build::build(
                &build::Selection {
                    manifest_path: manifest_path.as_deref(),
                    packages: Packages::One(package),
                    target_dir: target_dir.as_deref(),
                },
                &build::Generation {
                    back_end: back_end.as_deref(),
                    islands,
                },
                out.as_deref(),
                &build::Purpose::Package { name, specifier },
            )),
            Command::IslandToolchain { back_end, out } => {
                reported(island::toolchain::provided::provide(&back_end, &out))
            }
            Command::Replay { file } => reported(kept::replay(&file)),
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

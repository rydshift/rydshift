//! Command line, cargo integration and rustc callbacks.

mod island;
pub(super) mod wrapper;

use std::path::{Path, PathBuf};
use std::process::{Command as Process, ExitCode};

use serde::Deserialize;

use crate::codegen::typescript::Wasm;

pub const USAGE: &str = "usage:
  rydshift build [--manifest-path <Cargo.toml>] [-p <package>] [--wasm] --out <dir>
      Compile a package's library and binaries. The library becomes one TypeScript module per
      Rust module under <dir>; each binary goes under <dir>/bin/ and runs its `main` when loaded.
      Settings come from rydshift.toml beside the package manifest or at the workspace root.
  rydshift compile [--bin] [--wasm] <file.rs> --out <dir>
      Compile a single file as a library crate, or as a binary with --bin.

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
/// Overrides where `rydshift build` looks for its settings.
const CONFIG_ENV: &str = "RYDSHIFT_CONFIG";
const CONFIG_FILE: &str = "rydshift.toml";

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
        wasm: Wasm,
        out: PathBuf,
    },
    Compile {
        file: PathBuf,
        kind: CrateKind,
        wasm: Wasm,
        out: PathBuf,
    },
}

impl Command {
    pub fn parse(args: &[String]) -> Result<Command, String> {
        let mut rest = args.iter().skip(1);
        let subcommand = rest.next().ok_or("missing command")?;
        let mut manifest_path = None;
        let mut package = None;
        let mut out = None;
        let mut file = None;
        let mut kind = CrateKind::Library;
        let mut wasm = Wasm::Disabled;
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
                "--out" => out = Some(PathBuf::from(rest.next().ok_or("--out needs a value")?)),
                "--bin" => kind = CrateKind::Binary,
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
                wasm,
                out,
            }),
            "compile" => Ok(Command::Compile {
                file: file.ok_or("missing input file")?,
                kind,
                wasm,
                out,
            }),
            other => Err(format!("unknown command `{other}`")),
        }
    }

    pub fn run(self) -> ExitCode {
        match self {
            Command::Build {
                manifest_path,
                package,
                wasm,
                out,
            } => match build(manifest_path.as_deref(), package.as_deref(), wasm, &out) {
                Ok(code) => code,
                Err(message) => {
                    eprintln!("error: {message}");
                    ExitCode::FAILURE
                }
            },
            Command::Compile {
                file,
                kind,
                wasm,
                out,
            } => wrapper::compile_file(&file, kind, wasm, &out),
        }
    }
}

pub fn is_rustc_path(program: &str) -> bool {
    Path::new(program)
        .file_stem()
        .is_some_and(|stem| stem == "rustc")
}

/// The parts of `cargo metadata` the build reads. Cargo adds fields over time, so unknown ones
/// are ignored on purpose.
#[derive(Deserialize)]
struct Metadata {
    target_directory: PathBuf,
    workspace_root: PathBuf,
    packages: Vec<Package>,
}

/// `rydshift.toml`. An unknown key is an error: a misspelled setting must not pass silently.
#[derive(Deserialize, Default, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Config {
    #[serde(default)]
    wasm: bool,
}

impl Config {
    fn parse(text: &str) -> Result<Config, String> {
        toml::from_str(text).map_err(|error| error.to_string())
    }

    /// The settings from `RYDSHIFT_CONFIG` when set, otherwise from the first `rydshift.toml`
    /// found in `directories`; the defaults when there is none.
    fn load(directories: &[&Path]) -> Result<Config, String> {
        if let Some(path) = std::env::var_os(CONFIG_ENV).map(PathBuf::from) {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            return Config::parse(&text)
                .map_err(|error| format!("invalid {}: {error}", path.display()));
        }
        for directory in directories {
            let path = directory.join(CONFIG_FILE);
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    return Config::parse(&text)
                        .map_err(|error| format!("invalid {}: {error}", path.display()));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
            }
        }
        Ok(Config::default())
    }
}

#[derive(Deserialize)]
struct Package {
    name: String,
    manifest_path: PathBuf,
    targets: Vec<Target>,
}

/// A target of a package, as `cargo metadata` describes it.
#[derive(Deserialize)]
struct Target {
    name: String,
    /// What it is built as: `lib`, `bin`, and others.
    kind: Vec<String>,
}

fn metadata(manifest_path: Option<&Path>) -> Result<Metadata, String> {
    let mut cargo = Process::new("cargo");
    cargo.args(["metadata", "--no-deps", "--format-version", "1"]);
    if let Some(manifest_path) = manifest_path {
        cargo.arg("--manifest-path").arg(manifest_path);
    }
    let output = cargo
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("cannot read cargo metadata: {error}"))
}

/// The package to translate: the one named, or the one the manifest belongs to.
fn select_package<'metadata>(
    metadata: &'metadata Metadata,
    manifest_path: Option<&Path>,
    package: Option<&str>,
) -> Result<&'metadata Package, String> {
    if let Some(package) = package {
        return metadata
            .packages
            .iter()
            .find(|candidate| candidate.name == package)
            .ok_or_else(|| format!("no package `{package}` in the workspace"));
    }
    let manifest = manifest_path.map_or_else(|| PathBuf::from("Cargo.toml"), Path::to_path_buf);
    let manifest = std::fs::canonicalize(&manifest)
        .map_err(|error| format!("cannot resolve {}: {error}", manifest.display()))?;
    let own = metadata.packages.iter().find(|candidate| {
        std::fs::canonicalize(&candidate.manifest_path).is_ok_and(|path| path == manifest)
    });
    match (own, metadata.packages.as_slice()) {
        (Some(package), _) => Ok(package),
        (None, [only]) => Ok(only),
        (None, _) => Err(format!(
            "{} is a workspace manifest; pass -p <package>",
            manifest.display()
        )),
    }
}

/// `rydshift build`: cargo compiles dependencies normally and runs this binary as rustc for the
/// package's targets, which then write TypeScript after type checking. A crate with functions
/// set aside for an island is then compiled once more, for the island's target.
fn build(
    manifest_path: Option<&Path>,
    package: Option<&str>,
    wasm: Wasm,
    out: &Path,
) -> Result<ExitCode, String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("cannot locate the rydshift executable: {error}"))?;
    let metadata = metadata(manifest_path)?;
    let selected = select_package(&metadata, manifest_path, package)?;
    let package_directory = selected.manifest_path.parent().unwrap_or(Path::new("."));
    let config = Config::load(&[package_directory, &metadata.workspace_root])?;
    let wasm = if config.wasm { Wasm::Enabled } else { wasm };
    let package = selected.name.clone();
    let out = std::path::absolute(out)
        .map_err(|error| format!("cannot resolve {}: {error}", out.display()))?;
    // A target directory of its own, so rydshift's rustc never shares artifacts with plain
    // builds.
    let target_dir = metadata.target_directory.join("rydshift");
    let mut common = vec![
        "-p".to_string(),
        package.clone(),
        "--target-dir".to_string(),
        target_dir.display().to_string(),
    ];
    if let Some(manifest_path) = manifest_path {
        common.push("--manifest-path".to_string());
        common.push(manifest_path.display().to_string());
    }
    // Always re-analyze the package so its output is regenerated.
    let clean = Process::new("cargo")
        .arg("clean")
        .args(&common)
        .status()
        .map_err(|error| format!("cannot run cargo clean: {error}"))?;
    if !clean.success() {
        return Err("`cargo clean` failed".to_string());
    }
    let manifests = target_dir.join("islands");
    match std::fs::remove_dir_all(&manifests) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot empty {}: {error}", manifests.display())),
    }
    let mut check = Process::new("cargo");
    check
        .arg("check")
        .args(&common)
        .env("RUSTC_WORKSPACE_WRAPPER", &exe)
        .env(OUT_ENV, &out)
        .env(PACKAGE_ENV, &package)
        .env(MANIFESTS_ENV, &manifests)
        .env_remove(ISLAND_ENV);
    match wasm {
        Wasm::Enabled => check.env(WASM_ENV, "1"),
        Wasm::Disabled => check.env_remove(WASM_ENV),
    };
    let status = check
        .status()
        .map_err(|error| format!("cannot run cargo check: {error}"))?;
    if !status.success() {
        return Ok(ExitCode::FAILURE);
    }
    let binaries: Vec<String> = selected
        .targets
        .iter()
        .filter(|target| target.kind.iter().any(|kind| kind == "bin"))
        .map(|target| target.name.clone())
        .collect();
    let cargo = island::build::Cargo {
        exe: &exe,
        common: &common,
        package: &package,
        target_dir: &target_dir,
        binaries: &binaries,
    };
    island::build::build_islands(&cargo, &manifests, &out)?;
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn config_defaults_to_no_wasm() {
        assert_eq!(Config::parse(""), Ok(Config { wasm: false }));
    }

    #[test]
    fn config_opts_in_to_wasm() {
        assert_eq!(Config::parse("wasm = true\n"), Ok(Config { wasm: true }));
    }

    #[test]
    fn config_rejects_unknown_keys() {
        let error = Config::parse("wsam = true\n");
        assert!(
            error
                .as_ref()
                .is_err_and(|message| message.contains("wsam")),
            "{error:?}"
        );
    }

    #[test]
    fn config_rejects_a_wrong_type() {
        assert!(Config::parse("wasm = \"yes\"\n").is_err());
    }
}

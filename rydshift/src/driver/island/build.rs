//! The cargo run that compiles a crate's island, and what is checked of the result before it
//! is put beside the generated code.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use super::read_manifest;
use crate::codegen::traits::IslandTarget;
use crate::driver::{ISLAND_ENV, MANIFESTS_ENV, OUT_ENV, PACKAGE_ENV};
use crate::island::manifest::{Manifest, Unit};
use crate::island::wasm::{Declarations, declarations};

/// The exports every island has beside its own, from what its exports stand on.
const SUPPORT_EXPORTS: [&str; 6] = [
    "__rydshift_outcome",
    "__rydshift_message",
    "__rydshift_message_length",
    "__rydshift_input",
    "__rydshift_output",
    "__rydshift_output_length",
];

/// How cargo is run for the package being built.
pub(in crate::driver) struct Cargo<'build> {
    /// This program, which cargo runs in place of rustc.
    pub exe: &'build Path,
    /// The arguments every cargo run of the build takes: the package, where it is, and the
    /// target directory.
    pub common: &'build [String],
    pub package: &'build str,
    pub target_dir: &'build Path,
}

/// Where the flag that makes panics unwind is put for cargo to pass on.
#[derive(PartialEq, Eq, Debug)]
enum Unwinding {
    Environment { name: &'static str, value: OsString },
    Configuration(&'static str),
}

/// Unwinding is a flag every crate of an island is compiled with, the standard library
/// included, which a profile cannot ask for. Cargo takes such flags from the first of the
/// encoded variable, the plain variable and its configuration that has any, so the flag is
/// added to that one: `encoded` and `plain` are the two variables as the build was given
/// them.
fn unwinding(encoded: Option<OsString>, plain: Option<OsString>) -> Unwinding {
    match (encoded, plain) {
        (Some(mut value), _) => {
            if !value.is_empty() {
                value.push("\u{1f}");
            }
            value.push("-C\u{1f}panic=unwind");
            Unwinding::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value,
            }
        }
        (None, Some(mut value)) => {
            value.push(" -C panic=unwind");
            Unwinding::Environment {
                name: "RUSTFLAGS",
                value,
            }
        }
        (None, None) => Unwinding::Configuration("build.rustflags=[\"-C\", \"panic=unwind\"]"),
    }
}

/// What is wrong with the island `declared` describes, when it is not the one `manifest`
/// asks for.
fn check(manifest: &Manifest, declared: &Declarations) -> Result<(), String> {
    let name = &manifest.crate_name;
    let triple = manifest.target.triple();
    let missing = manifest
        .exports
        .iter()
        .map(String::as_str)
        .chain(SUPPORT_EXPORTS)
        .find(|export| !declared.exports.iter().any(|found| found == export));
    if let Some(export) = missing {
        return Err(format!(
            "rydshift: the island of `{name}` has no export `{export}`: what it reaches is not compiled for {triple}"
        ));
    }
    if let Some(import) = declared
        .imports
        .iter()
        .find(|import| !manifest.provides.contains(import))
    {
        return Err(format!(
            "rydshift: the island of `{name}` takes `{}` from `{}`, which its host does not provide",
            import.name, import.module
        ));
    }
    if !declared.tags {
        return Err(format!(
            "rydshift: the island of `{name}` aborts where it should unwind: `-C panic=unwind` did not reach its build, which a `rustflags` setting for {triple} in a cargo configuration keeps from it"
        ));
    }
    Ok(())
}

fn run(mut cargo: Process, what: &str) -> Result<(), String> {
    let status = cargo
        .status()
        .map_err(|error| format!("cannot run {what}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{what} failed"))
    }
}

/// Builds the island `manifest`, kept at `path`, describes, and puts it in `out`.
fn build_island(
    cargo: &Cargo<'_>,
    path: &Path,
    manifest: &Manifest,
    out: &Path,
) -> Result<(), String> {
    let name = &manifest.crate_name;
    if manifest.unit == Unit::Binary {
        return Err(format!(
            "rydshift: the binary `{name}` has functions that need an island, and only a library's island is built"
        ));
    }
    let triple = manifest.target.triple();
    // Cargo does not know what is written into the crate, so nothing it kept of an earlier
    // island is the one this manifest describes.
    let mut clean = Process::new("cargo");
    clean
        .arg("clean")
        .args(cargo.common)
        .args(["--target", triple]);
    run(clean, "`cargo clean` for the island")?;
    let mut build = Process::new("cargo");
    build.arg("rustc").args(cargo.common).args([
        "--lib",
        "--crate-type",
        "cdylib",
        "--target",
        triple,
    ]);
    match manifest.target {
        IslandTarget::Wasm32Wasip1 => {
            build.args([
                "-Zbuild-std=std,panic_unwind",
                // The island is compiled by LLVM whatever the profile's code generator is,
                // and carries no debug information to the page that loads it.
                "-Zcodegen-backend",
                "--config",
                "profile.dev.codegen-backend=\"llvm\"",
                "--config",
                "profile.dev.debug=false",
            ]);
            match unwinding(
                std::env::var_os("CARGO_ENCODED_RUSTFLAGS"),
                std::env::var_os("RUSTFLAGS"),
            ) {
                Unwinding::Environment { name, value } => build.env(name, value),
                Unwinding::Configuration(setting) => build.args(["--config", setting]),
            };
        }
    }
    build
        .env("RUSTC_WORKSPACE_WRAPPER", cargo.exe)
        .env(PACKAGE_ENV, cargo.package)
        .env(ISLAND_ENV, path)
        .env_remove(OUT_ENV)
        .env_remove(MANIFESTS_ENV);
    run(build, &format!("the build of the island of `{name}`"))?;
    let artifact = cargo
        .target_dir
        .join(triple)
        .join("debug")
        .join(format!("{name}.wasm"));
    let bytes = std::fs::read(&artifact)
        .map_err(|error| format!("cannot read {}: {error}", artifact.display()))?;
    let declared = declarations(&bytes).map_err(|malformed| {
        format!(
            "rydshift: the island at {} cannot be read: {malformed}",
            artifact.display()
        )
    })?;
    check(manifest, &declared)?;
    let destination = out.join(&manifest.artifact);
    destination
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&destination, &bytes))
        .map_err(|error| format!("cannot write {}: {error}", destination.display()))
}

/// Builds the island of every crate the analysis left a manifest for in `manifests`, and
/// puts each beside the code generated in `out`.
pub(in crate::driver) fn build_islands(
    cargo: &Cargo<'_>,
    manifests: &Path,
    out: &Path,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(manifests) {
        Ok(entries) => entries,
        // No crate of the package has an island.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", manifests.display())),
    };
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<PathBuf>, std::io::Error>>()
        .map_err(|error| format!("cannot read {}: {error}", manifests.display()))?;
    paths.sort();
    for path in paths {
        build_island(cargo, &path, &read_manifest(&path)?, out)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::PathBuf;

    use super::{Unwinding, check, unwinding};
    use crate::codegen::traits::{HostImport, IslandTarget};
    use crate::island::manifest::{Manifest, Unit};
    use crate::island::wasm::Declarations;

    fn import(name: &str) -> HostImport {
        HostImport {
            module: "host".to_owned(),
            name: name.to_owned(),
        }
    }

    fn manifest() -> Manifest {
        Manifest {
            crate_name: "codec".to_owned(),
            unit: Unit::Library,
            target: IslandTarget::Wasm32Wasip1,
            overflow_checks: true,
            debug_assertions: true,
            artifact: PathBuf::from("codec.wasm"),
            exports: vec!["__rydshift_island_4".to_owned()],
            provides: vec![import("write")],
            injections: Vec::new(),
            layouts: Vec::new(),
        }
    }

    /// The island the manifest asks for.
    fn island() -> Declarations {
        Declarations {
            imports: vec![import("write")],
            exports: [
                "_initialize",
                "__rydshift_island_4",
                "__rydshift_outcome",
                "__rydshift_message",
                "__rydshift_message_length",
                "__rydshift_input",
                "__rydshift_output",
                "__rydshift_output_length",
            ]
            .map(str::to_owned)
            .to_vec(),
            tags: true,
        }
    }

    #[test]
    fn the_island_asked_for_passes() {
        assert_eq!(check(&manifest(), &island()), Ok(()));
    }

    #[test]
    fn an_island_function_that_was_not_compiled_is_named() {
        let mut declared = island();
        declared
            .exports
            .retain(|export| export != "__rydshift_island_4");
        assert_eq!(
            check(&manifest(), &declared),
            Err("rydshift: the island of `codec` has no export `__rydshift_island_4`: what it reaches is not compiled for wasm32-wasip1".to_owned())
        );
    }

    #[test]
    fn an_island_without_what_its_exports_stand_on_is_refused() {
        let mut declared = island();
        declared
            .exports
            .retain(|export| export != "__rydshift_message");
        assert!(
            check(&manifest(), &declared)
                .is_err_and(|message| message.contains("has no export `__rydshift_message`"))
        );
    }

    #[test]
    fn what_the_host_does_not_provide_is_named() {
        let mut declared = island();
        declared.imports.push(import("random_get"));
        assert_eq!(
            check(&manifest(), &declared),
            Err("rydshift: the island of `codec` takes `random_get` from `host`, which its host does not provide".to_owned())
        );
    }

    #[test]
    fn an_island_that_cannot_unwind_is_refused() {
        let mut declared = island();
        declared.tags = false;
        assert!(
            check(&manifest(), &declared)
                .is_err_and(|message| message.contains("aborts where it should unwind"))
        );
    }

    #[test]
    fn the_flag_joins_whatever_already_carries_flags() {
        assert_eq!(
            unwinding(None, None),
            Unwinding::Configuration("build.rustflags=[\"-C\", \"panic=unwind\"]")
        );
        assert_eq!(
            unwinding(None, Some(OsString::from("--cfg tokio_unstable"))),
            Unwinding::Environment {
                name: "RUSTFLAGS",
                value: OsString::from("--cfg tokio_unstable -C panic=unwind"),
            }
        );
        assert_eq!(
            unwinding(
                Some(OsString::from("--cfg\u{1f}fast")),
                Some(OsString::from("ignored by cargo"))
            ),
            Unwinding::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from("--cfg\u{1f}fast\u{1f}-C\u{1f}panic=unwind"),
            }
        );
        assert_eq!(
            unwinding(Some(OsString::new()), None),
            Unwinding::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from("-C\u{1f}panic=unwind"),
            }
        );
    }
}

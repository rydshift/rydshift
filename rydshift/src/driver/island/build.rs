//! The cargo run that compiles a crate's island, and what is checked of the result before it
//! is put beside the generated code.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use super::super::toolchain::Toolchain;
use super::{read_manifest, write_manifest};
use crate::codegen::traits::IslandTarget;
use crate::driver::{ISLAND_ENV, MANIFESTS_ENV, OUT_ENV, PACKAGE_ENV};
use crate::island::manifest::{Injection, Manifest, Position, Unit, crate_key};
use crate::island::shim::entry_exports;
use crate::island::wasm::{Declarations, declarations};

/// How cargo is run for the package being built.
pub(in crate::driver) struct Cargo<'build> {
    pub toolchain: &'build Toolchain,
    /// This program, which cargo runs in place of rustc.
    pub exe: &'build Path,
    /// The arguments every cargo run of the build takes: the package, where it is, and the
    /// target directory.
    pub common: &'build [String],
    pub package: &'build str,
    pub target_dir: &'build Path,
    /// The package's binary targets, by the names cargo knows them by.
    pub binaries: &'build [String],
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

/// What is wrong with the island `declared` describes, when it is not the one that holds the
/// crates of `held`. The last of them is the crate the island is built for.
fn check(held: &[&Manifest], declared: &Declarations) -> Result<(), String> {
    let Some(built) = held.last() else {
        return Ok(());
    };
    let name = &built.crate_name;
    let triple = built.target.triple();
    for manifest in held {
        let entries = entry_exports(&crate_key(manifest.unit, &manifest.crate_name));
        let missing = manifest
            .exports
            .iter()
            .chain(&entries)
            .find(|export| !declared.exports.contains(export));
        if let Some(export) = missing {
            return Err(format!(
                "rydshift: the island of `{name}` has no export `{export}`: what it reaches is not compiled for {triple}"
            ));
        }
    }
    if let Some(import) = declared
        .imports
        .iter()
        .find(|import| !built.provides.contains(import))
    {
        // An import the crate declares is reported where it is declared.
        let declaration = held
            .iter()
            .flat_map(|manifest| &manifest.foreign)
            .find(|foreign| foreign.module == import.module && foreign.name == import.name)
            .map_or_else(String::new, |foreign| {
                format!(
                    "\n --> {}:{}:{}",
                    foreign.file.display(),
                    foreign.line,
                    foreign.column
                )
            });
        return Err(format!(
            "rydshift: the island of `{name}` takes `{}` from `{}`, which its host does not provide{declaration}",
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
        Err(format!("rydshift: {what} failed"))
    }
}

/// Which target of the package an island is built from.
enum Built<'target> {
    Library,
    /// A binary, by the name cargo knows it by.
    Binary(&'target str),
}

/// Builds the island that holds the crates of `held`, the last of which it is built for, and
/// puts it in `out`. The manifests are in `manifests`, where the wrapper finds each crate's.
fn build_island(
    cargo: &Cargo<'_>,
    manifests: &Path,
    built: &Built<'_>,
    held: &[&Manifest],
    out: &Path,
) -> Result<(), String> {
    let Some(manifest) = held.last() else {
        return Ok(());
    };
    let name = &manifest.crate_name;
    let triple = manifest.target.triple();
    // Cargo does not know what is written into the crate, so nothing it kept of an earlier
    // island is the one this manifest describes.
    let mut clean = cargo.toolchain.cargo();
    clean
        .arg("clean")
        .args(cargo.common)
        .args(["--target", triple]);
    run(clean, "`cargo clean` for the island")?;
    let mut build = cargo.toolchain.cargo();
    build.arg("rustc").args(cargo.common);
    let file = match built {
        Built::Library => {
            build.args(["--lib", "--crate-type", "cdylib"]);
            format!("{name}.wasm")
        }
        Built::Binary(target) => {
            build.args(["--bin", target]);
            format!("{target}.wasm")
        }
    };
    build.args(["--target", triple]);
    match manifest.target {
        IslandTarget::Wasm32Wasip1 => {
            build.args([
                "-Zbuild-std=std,panic_unwind",
                // The island is compiled by LLVM whatever the profile's code generator is,
                // carries no debug information to the page that loads it, and is optimized:
                // what runs in it is code no back end could translate, and runs as fast as
                // rustc makes it. Optimizing keeps the profile's overflow checks and debug
                // assertions, which the island's session holds to the analysis's.
                "-Zcodegen-backend",
                "--config",
                "profile.dev.codegen-backend=\"llvm\"",
                "--config",
                "profile.dev.debug=false",
                "--config",
                "profile.dev.opt-level=3",
            ]);
            match unwinding(
                std::env::var_os("CARGO_ENCODED_RUSTFLAGS"),
                std::env::var_os("RUSTFLAGS"),
            ) {
                Unwinding::Environment { name, value } => build.env(name, value),
                Unwinding::Configuration(setting) => build.args(["--config", setting]),
            };
            // What the crate declares and nothing defines is asked of the host, which the
            // check of the island's imports then names.
            build.args(["--", "-Clink-arg=--allow-undefined"]);
            // A binary's island is called into, and does not run its `main`: it is built
            // as one that initialises itself and waits.
            if let Built::Binary(_) = built {
                build.arg("-Zwasi-exec-model=reactor");
            }
        }
    }
    build
        .env("RUSTC_WORKSPACE_WRAPPER", cargo.exe)
        .env(PACKAGE_ENV, cargo.package)
        .env(ISLAND_ENV, manifests)
        .env_remove(OUT_ENV)
        .env_remove(MANIFESTS_ENV);
    run(build, &format!("the build of the island of `{name}`"))?;
    let artifact = cargo.target_dir.join(triple).join("debug").join(file);
    let bytes = std::fs::read(&artifact)
        .map_err(|error| format!("cannot read {}: {error}", artifact.display()))?;
    let declared = declarations(&bytes).map_err(|malformed| {
        format!(
            "rydshift: the island at {} cannot be read: {malformed}",
            artifact.display()
        )
    })?;
    check(held, &declared)?;
    let destination = out.join(&manifest.artifact);
    destination
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&destination, &bytes))
        .map_err(|error| format!("cannot write {}: {error}", destination.display()))
}

/// Leaves out every file generated for the crate of `manifest`, whose island could not be
/// built: none of the crate can run without it. A directory under `out` that this leaves empty
/// goes too; `out` itself is the caller's.
fn leave_out(manifest: &Manifest, out: &Path) -> Result<(), String> {
    for file in &manifest.output {
        let path = out.join(file);
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot remove {}: {error}", path.display())),
        }
        let mut directory = path.parent();
        while let Some(current) =
            directory.filter(|current| *current != out && current.starts_with(out))
        {
            let is_empty = std::fs::read_dir(current)
                .map_err(|error| format!("cannot read {}: {error}", current.display()))?
                .next()
                .is_none();
            if !is_empty {
                break;
            }
            std::fs::remove_dir(current)
                .map_err(|error| format!("cannot remove {}: {error}", current.display()))?;
            directory = current.parent();
        }
    }
    Ok(())
}

/// `build_island`, leaving out what was generated for the crate when its island fails.
fn build_or_leave_out(
    cargo: &Cargo<'_>,
    manifests: &Path,
    built: &Built<'_>,
    held: &[&Manifest],
    out: &Path,
) -> Result<(), String> {
    build_island(cargo, manifests, built, held, out).map_err(|failure| {
        match held.last().map(|manifest| leave_out(manifest, out)) {
            Some(Err(removal)) => format!("{failure}\n{removal}"),
            Some(Ok(())) | None => failure,
        }
    })
}

/// Builds the island of every crate the analysis left a manifest for in `manifests`, and
/// puts each beside the code generated in `out`. A library's island is its own; a binary's
/// is the program's, and holds the library's island functions too.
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
    let read = paths
        .iter()
        .map(|path| read_manifest(path))
        .collect::<Result<Vec<Manifest>, String>>()?;
    let library = read.iter().find(|manifest| manifest.unit == Unit::Library);
    if let Some(library) = library {
        build_or_leave_out(cargo, manifests, &Built::Library, &[library], out)?;
    }
    for binary in read.iter().filter(|manifest| manifest.unit == Unit::Binary) {
        let target = cargo
            .binaries
            .iter()
            .find(|target| target.replace('-', "_") == binary.crate_name)
            .ok_or_else(|| {
                format!(
                    "rydshift: the package has no binary target for the crate `{}`",
                    binary.crate_name
                )
            })?;
        // The library is linked into the binary's island whether or not the binary uses
        // it: a program's island holds every island function of the program.
        let linked = library.map(|library| {
            let mut linked = binary.clone();
            linked.injections.push(Injection {
                file: linked.root.clone(),
                position: Position::End,
                source: format!("extern crate {} as _;", library.crate_name),
            });
            linked
        });
        if let Some(linked) = &linked {
            write_manifest(manifests, linked)?;
        }
        let built = linked.as_ref().unwrap_or(binary);
        let held: Vec<&Manifest> = library.into_iter().chain([built]).collect();
        build_or_leave_out(cargo, manifests, &Built::Binary(target), &held, out)?;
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
    use crate::island::shim::entry_exports;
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
            exports: vec!["rydshift:lib:codec:island:4".to_owned()],
            provides: vec![import("write")],
            root: PathBuf::from("lib.rs"),
            injections: Vec::new(),
            files: Vec::new(),
            foreign: Vec::new(),
            output: Vec::new(),
            layouts: Vec::new(),
        }
    }

    /// The island the manifest asks for.
    fn island() -> Declarations {
        Declarations {
            imports: vec![import("write")],
            exports: ["_initialize", "rydshift:lib:codec:island:4"]
                .into_iter()
                .map(str::to_owned)
                .chain(entry_exports("lib:codec"))
                .collect(),
            tags: true,
        }
    }

    #[test]
    fn the_island_asked_for_passes() {
        assert_eq!(check(&[&manifest()], &island()), Ok(()));
    }

    #[test]
    fn an_island_function_that_was_not_compiled_is_named() {
        let mut declared = island();
        declared
            .exports
            .retain(|export| export != "rydshift:lib:codec:island:4");
        assert_eq!(
            check(&[&manifest()], &declared),
            Err("rydshift: the island of `codec` has no export `rydshift:lib:codec:island:4`: what it reaches is not compiled for wasm32-wasip1".to_owned())
        );
    }

    #[test]
    fn an_island_without_what_its_exports_stand_on_is_refused() {
        let mut declared = island();
        declared
            .exports
            .retain(|export| export != "rydshift:lib:codec:message");
        assert!(
            check(&[&manifest()], &declared).is_err_and(
                |message| message.contains("has no export `rydshift:lib:codec:message`")
            )
        );
    }

    #[test]
    fn a_binary_s_island_holds_its_library_s_island_functions_too() {
        let binary = Manifest {
            crate_name: "tool".to_owned(),
            unit: Unit::Binary,
            exports: vec!["rydshift:bin:tool:island:2".to_owned()],
            ..manifest()
        };
        let mut declared = island();
        declared
            .exports
            .push("rydshift:bin:tool:island:2".to_owned());
        declared.exports.extend(entry_exports("bin:tool"));
        assert_eq!(check(&[&manifest(), &binary], &declared), Ok(()));
        // The binary's island without the library's island functions.
        declared
            .exports
            .retain(|export| export != "rydshift:lib:codec:island:4");
        assert_eq!(
            check(&[&manifest(), &binary], &declared),
            Err("rydshift: the island of `tool` has no export `rydshift:lib:codec:island:4`: what it reaches is not compiled for wasm32-wasip1".to_owned())
        );
    }

    #[test]
    fn what_the_host_does_not_provide_is_named() {
        let mut declared = island();
        declared.imports.push(import("random_get"));
        assert_eq!(
            check(&[&manifest()], &declared),
            Err("rydshift: the island of `codec` takes `random_get` from `host`, which its host does not provide".to_owned())
        );
    }

    #[test]
    fn an_island_that_cannot_unwind_is_refused() {
        let mut declared = island();
        declared.tags = false;
        assert!(
            check(&[&manifest()], &declared)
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

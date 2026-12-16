//! The cargo run that compiles a crate's island, and what is checked of the result before it
//! is put beside the generated code.

use std::num::NonZeroUsize;
use std::path::Path;
use std::process::Command as Process;

use rydshift_ir::backend::{BuiltIsland, Codegen, IslandTarget};
use rydshift_ir::island::manifest::{Manifest, crate_key, held_target};

use super::super::toolchain::Toolchain;
use super::binary::{BinaryArtifact, executable_suffix};
use super::cache::{island_cache_stamp, prepare_island_target_dir};
use super::copies::copies;
use super::exports::HELD_ENV;
use super::panics::{PanicFlags, panic_flags};
use super::target::{CompiledTarget, compiled_target};
use super::units::{Expected, forget_others};
use super::written::sessions;
use crate::driver::messages;
use crate::driver::roles::{host_arguments, package_arguments};
use crate::driver::tool::PLATFORMS_ENV;
use crate::driver::{BINARY_ENV, ISLAND_ENV, MANIFESTS_ENV, OUT_ENV, PACKAGE_ENV};

/// How cargo is run for the package being built.
pub(in crate::driver) struct Cargo<'build> {
    pub toolchain: &'build Toolchain,
    /// The back end the islands are for, which checks each before it is kept.
    pub back_end: &'build dyn Codegen,
    /// This program, which cargo runs in place of rustc.
    pub exe: &'build Path,
    /// The arguments every cargo run of the build takes: the package, where it is, its features
    /// and the target directory.
    pub arguments: &'build [String],
    /// The platforms the back end reaches, as the island's sessions are told of them.
    pub platforms: &'build str,
    pub package: &'build str,
    /// The package's manifest, where the build names one.
    pub manifest_path: Option<&'build Path>,
    pub target_dir: &'build Path,
    /// The package's binary targets, by the names cargo knows them by.
    pub binaries: &'build [String],
    /// How many crates the island's cargo compiles at once, where `[island]` says; cargo's own
    /// count otherwise.
    pub jobs: Option<NonZeroUsize>,
}

/// Which target of the package an island is built from.
pub(super) enum Built<'target> {
    Library,
    /// A binary, by the name cargo knows it by.
    Binary(&'target str),
}

/// An island to build.
struct Island<'build> {
    built: &'build Built<'build>,
    /// The crates it holds.
    held: &'build [&'build Manifest],
    /// The one of them it is built for.
    manifest: &'build Manifest,
    target: &'build IslandTarget,
}

/// The cargo run that builds `island`, for `compiled`, what its target is to cargo, with the arguments `copied` that have it compile copies of packages.
fn command(
    cargo: &Cargo<'_>,
    manifests: &Path,
    island: &Island<'_>,
    compiled: &CompiledTarget,
    copied: &[String],
) -> Result<Process, String> {
    let Island {
        built,
        held,
        manifest,
        target,
    } = island;
    let name = &manifest.crate_name;
    let mut build = cargo.toolchain.cargo();
    build
        .arg("rustc")
        .args(cargo.arguments)
        .args(package_arguments(cargo.package))
        .args(host_arguments())
        .args(copied)
        .arg(messages::FORMAT);
    if let Some(jobs) = cargo.jobs {
        build.args(["--jobs", &jobs.to_string()]);
    }
    let artifact = match built {
        Built::Library => {
            build.arg("--lib");
            &target.library
        }
        Built::Binary(binary) => {
            build.args(["--bin", binary]);
            &target.binary
        }
    };
    match (built, artifact.crate_type) {
        (Built::Library, Some(crate_type)) => {
            build
                .args(["--crate-type", crate_type.as_str()])
                .env_remove(BINARY_ENV);
        }
        // Cargo takes a crate type for a library alone, so the binary's session is told it.
        (Built::Binary(_), Some(crate_type)) => {
            let binary = serde_json::to_string(&BinaryArtifact {
                crate_name: name.clone(),
                crate_type,
                executable_suffix: executable_suffix(&target.triple).to_owned(),
            })
            .map_err(|error| format!("cannot pass on the island of `{name}`: {error}"))?;
            build.env(BINARY_ENV, binary);
        }
        (Built::Library | Built::Binary(_), None) => {
            build.env_remove(BINARY_ENV);
        }
    }
    build
        .args(compiled.arguments())
        .envs(compiled.c_environment(held.iter().any(|manifest| manifest.threads)));
    build.args([
        // The island is compiled by LLVM whatever the profile's code generator is, carries no
        // debug information, and is optimized: what runs in it is code no back end could
        // translate, and runs as fast as rustc makes it. Optimizing keeps the profile's
        // overflow checks and debug assertions, which the island's session holds to the
        // analysis's.
        "--config",
        "profile.dev.codegen-backend=\"llvm\"",
        "--config",
        "profile.dev.debug=false",
        "--config",
        "profile.dev.opt-level=3",
        // A package compiled from a copy is a path dependency, which the profile would compile
        // incrementally: a session that only grows the memory of an optimized compilation.
        "--config",
        "profile.dev.incremental=false",
    ]);
    match panic_flags(
        manifest.panics,
        &compiled.rust_flags(manifest.panics),
        std::env::var_os("CARGO_ENCODED_RUSTFLAGS"),
        std::env::var_os("RUSTFLAGS"),
    )? {
        PanicFlags::Environment { name, value } => build.env(name, value),
        PanicFlags::Configuration(setting) => build.args(["--config", &setting]),
    };
    if !artifact.flags.is_empty() {
        build.arg("--").args(&artifact.flags);
    }
    let held_keys: Vec<String> = held
        .iter()
        .map(|manifest| crate_key(manifest.unit, &manifest.identity))
        .collect();
    let held_keys = serde_json::to_string(&held_keys)
        .map_err(|error| format!("cannot pass on what the island of `{name}` holds: {error}"))?;
    // Every crate of the island goes through the wrapper, a dependency with island functions
    // the package reaches too.
    build
        .env(HELD_ENV, held_keys)
        .env("RUSTC_WRAPPER", cargo.exe)
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env(PACKAGE_ENV, cargo.package)
        .env(PLATFORMS_ENV, cargo.platforms)
        .env(ISLAND_ENV, manifests)
        .env_remove(OUT_ENV)
        .env_remove(MANIFESTS_ENV);
    Ok(build)
}

/// Builds the island that holds the crates of `held`, the last of which it is built for, and
/// puts it in `out`. `manifests` is where the wrapper finds what is written into each crate, and
/// `expected` how every package of the build has each crate compiled.
fn build_island(
    cargo: &Cargo<'_>,
    manifests: &Path,
    expected: &[Expected<'_>],
    built: &Built<'_>,
    held: &[&Manifest],
    out: &Path,
) -> Result<(), String> {
    let (Some(manifest), Some(target)) = (held.last(), held_target(held)) else {
        return Ok(());
    };
    let name = &manifest.crate_name;
    let compiled = compiled_target(
        cargo.toolchain,
        target,
        (
            manifest.atomic_width,
            manifest.table_group,
            &manifest.numbering,
        ),
    )?;
    let kept = cargo.target_dir.join(&compiled.directory);
    let file = match built {
        Built::Library => target.library.file_name(name),
        Built::Binary(binary) => match target.binary.crate_type {
            // The session writes it where cargo has the binary.
            Some(_) => format!("{binary}{}", executable_suffix(&target.triple)),
            None => target.binary.file_name(binary),
        },
    };
    let path = kept.join("debug").join(file);
    let island_stamp = island_cache_stamp(manifest, &compiled.rust_flags(manifest.panics));
    prepare_island_target_dir(&kept, &island_stamp, expected)?;
    // A package whose manifest leaves WASI without what unix has is compiled from a copy.
    let copied = copies(cargo.toolchain, cargo.manifest_path, &kept)?;
    let island = Island {
        built,
        held,
        manifest,
        target,
    };
    let run = || -> Result<messages::Ran, String> {
        messages::run(command(cargo, manifests, &island, &compiled, &copied)?)
    };
    let mut ran = run()?;
    // Cargo keeps a crate by what it knows of it, and may have kept one compiled for another
    // package of the build, with something else written into it.
    if forget_others(&kept, manifests, &sessions(cargo.platforms), &ran.artifacts)? {
        ran = run()?;
    }
    if !ran.succeeded {
        return Err(format!(
            "rydshift: the build of the island of `{name}` failed"
        ));
    }
    let bytes =
        std::fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    cargo.back_end.check_island(&BuiltIsland {
        path: &path,
        bytes: &bytes,
        held,
        target,
    })?;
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
pub(super) fn build_or_leave_out(
    cargo: &Cargo<'_>,
    manifests: &Path,
    expected: &[Expected<'_>],
    built: &Built<'_>,
    held: &[&Manifest],
    out: &Path,
) -> Result<(), String> {
    build_island(cargo, manifests, expected, built, held, out).map_err(|failure| {
        match held.last().map(|manifest| leave_out(manifest, out)) {
            Some(Err(removal)) => format!("{failure}\n{removal}"),
            Some(Ok(())) | None => failure,
        }
    })
}

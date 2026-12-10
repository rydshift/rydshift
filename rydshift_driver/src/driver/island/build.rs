//! The cargo run that compiles a crate's island, and what is checked of the result before it
//! is put beside the generated code.

use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::process::Command as Process;

use rydshift_ir::backend::{BuiltIsland, Codegen, IslandTables};
use rydshift_ir::island::manifest::{Manifest, held_target};

use super::super::toolchain::Toolchain;
use super::binary::BinaryArtifact;
use super::panics::{PanicFlags, build_std, panic_flags};
use super::target::compiled_target;
use super::{DEPENDENCIES, HOSTED};
use crate::driver::tool::PLATFORMS_ENV;
use crate::driver::{BINARY_ENV, ISLAND_ENV, MANIFESTS_ENV, OUT_ENV, PACKAGE_ENV, TABLES_ENV};

/// How cargo is run for the package being built.
pub(in crate::driver) struct Cargo<'build> {
    pub toolchain: &'build Toolchain,
    /// The back end the islands are for, which checks each before it is kept.
    pub back_end: &'build dyn Codegen,
    /// This program, which cargo runs in place of rustc.
    pub exe: &'build Path,
    /// The arguments every cargo run of the build takes: the package, where it is, and the
    /// target directory.
    pub common: &'build [String],
    /// The package's features, which every run but `cargo clean` takes.
    pub features: &'build [String],
    /// The platforms the back end reaches, as the island's sessions are told of them.
    pub platforms: &'build str,
    pub package: &'build str,
    pub target_dir: &'build Path,
    /// Where the driver writes the specifications of the targets it makes, which is no directory
    /// cargo cleans.
    pub targets: &'build Path,
    /// The package's binary targets, by the names cargo knows them by.
    pub binaries: &'build [String],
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
pub(super) enum Built<'target> {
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
    let (Some(manifest), Some(target)) = (held.last(), held_target(held)) else {
        return Ok(());
    };
    let name = &manifest.crate_name;
    let compiled = compiled_target(
        cargo.toolchain,
        target,
        cargo.targets,
        manifest.atomic_width,
        manifest.table_group,
    )?;
    // Cargo does not know what is written into crates that hold island code or codecs. Keep
    // `-Zbuild-std` and untouched dependencies cached while purging every previously or currently
    // injected crate whenever the island build settings match.
    let kept = cargo.target_dir.join(&compiled.directory);
    let mut build = cargo.toolchain.cargo();
    build.arg("rustc").args(cargo.common).args(cargo.features);
    let (artifact, file) = match built {
        Built::Library => {
            build.arg("--lib");
            (&target.library, target.library.file_name(name))
        }
        Built::Binary(binary) => {
            build.args(["--bin", binary]);
            (&target.binary, target.binary.file_name(binary))
        }
    };
    let path = cargo
        .target_dir
        .join(&compiled.directory)
        .join("debug")
        .join(file);
    let island_stamp = island_cache_stamp(
        manifest,
        compiled.tables(),
        &compiled.rust_flags(manifest.panics),
        compiled.has_standard_library(),
    );
    prepare_island_target_dir(&kept, manifests, held, cargo.package, &path, &island_stamp)?;
    match (built, artifact.crate_type) {
        (Built::Library, Some(crate_type)) => {
            build
                .args(["--crate-type", crate_type.as_str()])
                .env_remove(BINARY_ENV);
        }
        // Cargo takes a crate type for a library alone, so the binary's session is told it.
        (Built::Binary(_), Some(crate_type)) => {
            if let Some(directory) = path.parent() {
                std::fs::create_dir_all(directory)
                    .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
            }
            let binary = serde_json::to_string(&BinaryArtifact {
                crate_name: name.clone(),
                crate_type,
                path: path.clone(),
            })
            .map_err(|error| format!("cannot pass on the island of `{name}`: {error}"))?;
            build.env(BINARY_ENV, binary);
        }
        (Built::Library | Built::Binary(_), None) => {
            build.env_remove(BINARY_ENV);
        }
    }
    build.args(compiled.arguments());
    match compiled.tables() {
        IslandTables::InsertionOrdered => build.env(TABLES_ENV, "1"),
        IslandTables::Hashed => build.env_remove(TABLES_ENV),
    };
    if let Some(standard) =
        build_std(manifest.panics, target).filter(|_| !compiled.has_standard_library())
    {
        build.arg(standard);
    }
    build.args([
        // The island is compiled by LLVM whatever the profile's code generator is, carries no
        // debug information, and is optimized: what runs in it is code no back end could
        // translate, and runs as fast as rustc makes it. Optimizing keeps the profile's
        // overflow checks and debug assertions, which the island's session holds to the
        // analysis's.
        "-Zcodegen-backend",
        "--config",
        "profile.dev.codegen-backend=\"llvm\"",
        "--config",
        "profile.dev.debug=false",
        "--config",
        "profile.dev.opt-level=3",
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
    let linked = compiled.link_flags();
    if !artifact.flags.is_empty() || !linked.is_empty() {
        build.arg("--").args(&artifact.flags).args(linked);
    }
    // Every crate of the island goes through the wrapper, a dependency with island functions
    // the package reaches too.
    build
        .env("RUSTC_WRAPPER", cargo.exe)
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env(PACKAGE_ENV, cargo.package)
        .env(PLATFORMS_ENV, cargo.platforms)
        .env(ISLAND_ENV, manifests)
        .env_remove(OUT_ENV)
        .env_remove(MANIFESTS_ENV);
    run(build, &format!("the build of the island of `{name}`"))?;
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

fn island_cache_stamp(
    manifest: &Manifest,
    tables: IslandTables,
    rust_flags: &[String],
    has_std: bool,
) -> String {
    let mut hasher = DefaultHasher::new();
    std::mem::discriminant(&manifest.panics).hash(&mut hasher);
    manifest.atomic_width.hash(&mut hasher);
    std::mem::discriminant(&manifest.table_group).hash(&mut hasher);
    manifest.overflow_checks.hash(&mut hasher);
    manifest.debug_assertions.hash(&mut hasher);
    matches!(tables, IslandTables::InsertionOrdered).hash(&mut hasher);
    rust_flags.hash(&mut hasher);
    has_std.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn prepare_island_target_dir(
    kept: &Path,
    manifests: &Path,
    held: &[&Manifest],
    package: &str,
    artifact_path: &Path,
    stamp: &str,
) -> Result<(), String> {
    let stamp_file = kept.join("island.stamp");
    let injected_file = kept.join("injected.txt");
    let current = injected_crate_names(manifests, held, package);
    let stamp_matches = std::fs::read_to_string(&stamp_file)
        .ok()
        .is_some_and(|existing| existing == stamp);
    if !stamp_matches {
        match std::fs::remove_dir_all(kept) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot remove {}: {error}", kept.display())),
        }
        std::fs::create_dir_all(kept)
            .map_err(|error| format!("cannot create {}: {error}", kept.display()))?;
        std::fs::write(&stamp_file, stamp)
            .map_err(|error| format!("cannot write {}: {error}", stamp_file.display()))?;
    } else {
        let mut purge = current.clone();
        if let Ok(previous) = std::fs::read_to_string(&injected_file) {
            for line in previous.lines().filter(|line| !line.is_empty()) {
                purge.insert(line.to_owned());
            }
        }
        purge_injected_crates(kept, artifact_path, &purge)?;
    }
    let list: String = current
        .into_iter()
        .map(|name| format!("{name}\n"))
        .collect();
    std::fs::write(&injected_file, list)
        .map_err(|error| format!("cannot write {}: {error}", injected_file.display()))
}

fn injected_crate_names(manifests: &Path, held: &[&Manifest], package: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    names.insert(package.replace('-', "_"));
    for manifest in held {
        names.insert(manifest.crate_name.replace('-', "_"));
    }
    for dir in [
        manifests.to_path_buf(),
        manifests.join(DEPENDENCIES),
        manifests.join(HOSTED),
    ] {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                continue;
            };
            let Some(stem) = name.strip_suffix(".json") else {
                continue;
            };
            if let Some(crate_name) = stem
                .strip_prefix("lib-")
                .or_else(|| stem.strip_prefix("bin-"))
            {
                names.insert(crate_name.replace('-', "_"));
            }
        }
    }
    names
}

fn purge_injected_crates(
    kept: &Path,
    artifact_path: &Path,
    crates: &BTreeSet<String>,
) -> Result<(), String> {
    match std::fs::remove_file(artifact_path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "cannot remove {}: {error}",
                artifact_path.display()
            ));
        }
    }
    let debug = kept.join("debug");
    for sub in ["deps", ".fingerprint", "incremental"] {
        let dir = debug.join(sub);
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                continue;
            };
            if entry_matches_any_crate(name, crates) {
                let path = entry.path();
                let removed = if path.is_dir() {
                    std::fs::remove_dir_all(&path)
                } else {
                    std::fs::remove_file(&path)
                };
                match removed {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(format!("cannot remove {}: {error}", path.display())),
                }
            }
        }
    }
    Ok(())
}

fn entry_matches_any_crate(entry_name: &str, crates: &BTreeSet<String>) -> bool {
    let trimmed = entry_name.strip_prefix("lib").unwrap_or(entry_name);
    let prefix = trimmed
        .split(['-', '.'])
        .next()
        .map(|part| part.replace('-', "_"));
    if let Some(prefix) = prefix
        && crates.contains(&prefix)
    {
        return true;
    }
    // Cargo `.fingerprint/<pkg>-<hash>` uses hyphens for package names, while crate names use `_`.
    let normalized = trimmed.replace('-', "_");
    crates.iter().any(|krate| {
        normalized.starts_with(krate)
            && matches!(
                normalized.as_bytes().get(krate.len()),
                Some(b'_' | b'.') | None
            )
    })
}

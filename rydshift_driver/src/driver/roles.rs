//! What a crate is to a cargo run of a build: a crate of the package built, or a dependency of it.
//! A library that is both, as a member of a workspace other members depend on, is analysed and
//! compiled otherwise as each, so cargo is told of the role and keeps a unit for each side by
//! side: building another package discards nothing.

use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{Unit, unit_name};

use super::PACKAGE_ENV;
use super::resume::remove_directory;

/// The file beside what cargo keeps of a unit compiled as a crate of the package built.
const MARKER: &str = "rydshift-package";

/// The directory of a package's files where each of its crates says which unit made them.
const UNITS: &str = "units";

/// The arguments that have cargo tell the crates of `package` from the same crates as
/// dependencies: a flag no code reads, which cargo counts in what a unit is.
pub(super) fn package_arguments(package: &str) -> [String; 3] {
    [
        "-Zprofile-rustflags".to_owned(),
        "--config".to_owned(),
        format!("profile.dev.package.{package}.rustflags=[\"--cfg=rydshift_package\"]"),
    ]
}

/// The arguments that have cargo compile what runs on the host, build scripts and procedural
/// macros, alike for the analysis and for an island, whose crates have profiles of their own.
pub(super) fn host_arguments() -> impl Iterator<Item = &'static str> {
    [
        "-Zcodegen-backend",
        "--config",
        "profile.dev.build-override.codegen-backend=\"llvm\"",
        "--config",
        "profile.dev.build-override.debug=false",
        "--config",
        "profile.dev.build-override.incremental=false",
    ]
    .into_iter()
}

/// Whether cargo runs this session for a crate of the package the build is of.
pub(super) fn is_package() -> bool {
    std::env::var_os("CARGO_PRIMARY_PACKAGE").is_some()
        && std::env::var(PACKAGE_ENV)
            .is_ok_and(|package| std::env::var("CARGO_PKG_NAME").is_ok_and(|name| name == package))
}

/// Where cargo keeps the unit whose outputs rustc writes to `out_dir`.
pub(super) fn unit_of(out_dir: &Path) -> Result<&Path, String> {
    out_dir.parent().ok_or_else(|| {
        format!(
            "rydshift: cargo keeps no unit around its output directory {}",
            out_dir.display()
        )
    })
}

/// Marks the unit whose outputs rustc writes to `out_dir` as one of the package built.
pub(super) fn mark(out_dir: &Path) -> Result<(), String> {
    let marker = unit_of(out_dir)?.join(MARKER);
    std::fs::write(&marker, "")
        .map_err(|error| format!("cannot write {}: {error}", marker.display()))
}

/// Says in `package`, where a package's files are, that the unit writing to `out_dir` made those of
/// its crate kept as `name`.
pub(super) fn record_unit(package: &Path, name: &str, out_dir: &Path) -> Result<(), String> {
    let directory = package.join(UNITS);
    let path = directory.join(name);
    std::fs::create_dir_all(&directory)
        .and_then(|()| std::fs::write(&path, out_dir.as_os_str().as_encoded_bytes()))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Whether the files in `package` of its crate kept as `name` are those the unit writing to
/// `out_dir` made. Cargo keeps a unit for each of what a package was built with, as another
/// version of a dependency, and the package keeps the files of the last.
pub(super) fn is_recorded(package: &Path, name: &str, out_dir: &Path) -> Result<bool, String> {
    let path = package.join(UNITS).join(name);
    match std::fs::read(&path) {
        Ok(recorded) => Ok(recorded == out_dir.as_os_str().as_encoded_bytes()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

/// Has cargo forget the unit whose outputs rustc wrote to `out_dir`.
pub(super) fn forget(out_dir: &Path) -> Result<(), String> {
    remove_directory(unit_of(out_dir)?)
}

/// Whether the unit whose outputs rustc writes to `out_dir` is one of the package built.
pub(super) fn is_marked(out_dir: &Path) -> Result<bool, String> {
    Ok(unit_of(out_dir)?.join(MARKER).exists())
}

/// A library or a binary cargo keeps in a profile's directory.
pub(super) struct Kept {
    /// The unit's directory.
    pub path: PathBuf,
    pub package: String,
    /// The name rydshift's files have for the crate.
    pub name: String,
    /// Whether it is a crate of the package built.
    pub marked: bool,
}

/// The libraries and binaries cargo keeps in `debug`, the profile directory of a target.
pub(super) fn kept_units(debug: &Path) -> Result<Vec<Kept>, String> {
    let mut kept = Vec::new();
    for package in directories_or_files(&debug.join("build"))? {
        let Some(name) = package.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        for unit in directories_or_files(&package)? {
            let Some(crate_name) = kept_name(&unit)? else {
                continue;
            };
            kept.push(Kept {
                package: name.to_owned(),
                name: crate_name,
                marked: unit.join(MARKER).exists(),
                path: unit,
            });
        }
    }
    Ok(kept)
}

/// The name rydshift's files have for the crate of the unit at `unit`, where it is a library or a
/// binary: cargo names its fingerprint for the target.
fn kept_name(unit: &Path) -> Result<Option<String>, String> {
    Ok(directories_or_files(&unit.join("fingerprint"))?
        .iter()
        .filter_map(|path| path.file_name()?.to_str())
        .find_map(|file| {
            let (kind, target) = file.split_once('-')?;
            // What cargo says of the target is in a file of the same name and an extension.
            let kind = match (kind, target.contains('.')) {
                ("lib", false) => Unit::Library,
                ("bin", false) => Unit::Binary,
                (_, _) => return None,
            };
            Some(unit_name(kind, &target.replace('-', "_")))
        }))
}

/// Has cargo forget the crates of the package `package` kept in `debug`, the profile directory of
/// a target, as the package built.
pub(super) fn forget_package(debug: &Path, package: &str) -> Result<(), String> {
    for unit in kept_units(debug)? {
        if unit.marked && unit.package == package {
            remove_directory(&unit.path)?;
        }
    }
    Ok(())
}

/// What is in `directory`, which may not be there.
fn directories_or_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("cannot read {}: {error}", directory.display())),
    };
    entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{forget, forget_package, is_recorded, kept_units, mark, record_unit};
    use crate::driver::resume::remove_directory;

    fn scratch(test: &str) -> Result<PathBuf, String> {
        let directory =
            std::env::temp_dir().join(format!("rydshift-roles-{test}-{}", std::process::id()));
        remove_directory(&directory)?;
        Ok(directory)
    }

    /// A unit of `package` in `debug` as cargo keeps it, of the library crate `library`.
    fn unit(debug: &Path, package: &str, hash: &str, library: &str) -> Result<PathBuf, String> {
        let unit = debug.join("build").join(package).join(hash);
        let out = unit.join("out");
        let fingerprint = unit.join("fingerprint");
        std::fs::create_dir_all(&out)
            .and_then(|()| std::fs::create_dir_all(&fingerprint))
            .and_then(|()| std::fs::write(fingerprint.join(format!("lib-{library}")), ""))
            .map_err(|error| error.to_string())?;
        Ok(out)
    }

    #[test]
    fn a_package_is_forgotten_as_the_one_built_and_not_as_a_dependency() -> Result<(), String> {
        let debug = scratch("forgotten")?;
        let built = unit(&debug, "md-5", "a", "md5")?;
        let linked = unit(&debug, "md-5", "b", "md5")?;
        let other = unit(&debug, "md-5-more", "c", "md5-more")?;
        std::fs::write(debug.join("build/md-5/b/fingerprint/lib-md5.json"), "")
            .map_err(|error| error.to_string())?;
        mark(&built)?;
        let mut kept: Vec<(String, String, bool)> = kept_units(&debug)?
            .into_iter()
            .map(|unit| (unit.package, unit.name, unit.marked))
            .collect();
        kept.sort();
        let named =
            |package: &str, name: &str, marked| (package.to_owned(), name.to_owned(), marked);
        assert_eq!(
            kept,
            [
                named("md-5", "lib-md5", false),
                named("md-5", "lib-md5", true),
                named("md-5-more", "lib-md5_more", false),
            ]
        );

        forget_package(&debug, "md-5")?;
        assert!(!built.exists() && linked.exists() && other.exists());
        remove_directory(&debug)
    }

    #[test]
    fn a_package_s_files_are_those_of_the_unit_that_made_them_last() -> Result<(), String> {
        let root = scratch("recorded")?;
        let (first, second) = (
            unit(&root, "app", "a", "app")?,
            unit(&root, "app", "b", "app")?,
        );
        let package = root.join("packages/app");
        assert!(!is_recorded(&package, "lib-app", &first)?);
        record_unit(&package, "lib-app", &first)?;
        record_unit(&package, "lib-app", &second)?;
        assert!(!is_recorded(&package, "lib-app", &first)?);
        assert!(is_recorded(&package, "lib-app", &second)?);
        forget(&first)?;
        assert!(!first.exists() && second.exists());
        remove_directory(&root)
    }
}

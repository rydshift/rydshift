//! What the build reads of `cargo metadata`: the workspace, its packages and their targets.

use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::Unit;
use serde::Deserialize;

use super::toolchain::Toolchain;

/// The parts of `cargo metadata` the build reads. Cargo adds fields over time, so unknown ones
/// are ignored on purpose.
#[derive(Deserialize)]
pub(super) struct Metadata {
    pub target_directory: PathBuf,
    pub workspace_root: PathBuf,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
pub(super) struct Package {
    pub name: String,
    pub version: String,
    pub license: Option<String>,
    pub manifest_path: PathBuf,
    targets: Vec<Target>,
}

impl Package {
    /// Its library's crate name, where it has one.
    pub(super) fn library(&self) -> Option<String> {
        self.targets
            .iter()
            .find(|target| target.is_library())
            .map(Target::crate_name)
    }

    /// The crate names of its library and binaries.
    pub(super) fn crates(&self) -> Vec<String> {
        self.targets
            .iter()
            .filter(|target| target.is_library() || target.is_binary())
            .map(Target::crate_name)
            .collect()
    }

    /// Whether each of its crates named `crate_name` is its library or a binary.
    pub(super) fn units_named(&self, crate_name: &str) -> Vec<Unit> {
        self.targets
            .iter()
            .filter(|target| target.crate_name() == crate_name)
            .filter_map(|target| match (target.is_library(), target.is_binary()) {
                (true, _) => Some(Unit::Library),
                (false, true) => Some(Unit::Binary),
                (false, false) => None,
            })
            .collect()
    }

    /// The names its library shares with a binary.
    pub(super) fn namesakes(&self) -> Vec<String> {
        self.library()
            .filter(|name| self.units_named(name).len() > 1)
            .into_iter()
            .collect()
    }

    /// Its binary targets, by the names cargo knows them by.
    pub(super) fn binaries(&self) -> Vec<String> {
        self.targets
            .iter()
            .filter(|target| target.is_binary())
            .map(|target| target.name.clone())
            .collect()
    }
}

/// A target of a package, as `cargo metadata` describes it.
#[derive(Deserialize)]
struct Target {
    name: String,
    /// What it is built as: `lib`, `bin`, and others.
    kind: Vec<String>,
}

impl Target {
    fn is_library(&self) -> bool {
        self.kind.iter().any(|kind| kind == "lib" || kind == "rlib")
    }

    fn is_binary(&self) -> bool {
        self.kind.iter().any(|kind| kind == "bin")
    }

    /// The name rustc knows it by, which has no hyphen.
    fn crate_name(&self) -> String {
        self.name.replace('-', "_")
    }
}

/// Which packages of a workspace a build is of.
pub enum Packages {
    /// The one named, or the one the manifest belongs to.
    One(Option<String>),
    /// Every one with a library or a binary, but those excluded by name.
    Workspace { excluded: Vec<String> },
}

impl Metadata {
    /// The names a library and a binary of one package share.
    pub(super) fn namesakes(&self) -> Vec<String> {
        self.packages.iter().flat_map(Package::namesakes).collect()
    }

    /// The crate names of every package's library and binaries.
    pub(super) fn crates(&self) -> impl Iterator<Item = String> {
        self.packages.iter().flat_map(Package::crates)
    }
}

pub(super) fn metadata(
    toolchain: &Toolchain,
    manifest_path: Option<&Path>,
) -> Result<Metadata, String> {
    let mut cargo = toolchain.cargo();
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

/// The packages to translate, as `packages` says.
pub(super) fn select_packages<'metadata>(
    metadata: &'metadata Metadata,
    manifest_path: Option<&Path>,
    packages: &Packages,
) -> Result<Vec<&'metadata Package>, String> {
    let excluded = match packages {
        Packages::One(package) => {
            return select_package(metadata, manifest_path, package.as_deref())
                .map(|package| vec![package]);
        }
        Packages::Workspace { excluded } => excluded,
    };
    if let Some(unknown) = excluded.iter().find(|name| {
        !metadata
            .packages
            .iter()
            .any(|package| package.name == **name)
    }) {
        return Err(format!("no package `{unknown}` in the workspace"));
    }
    let selected: Vec<&Package> = metadata
        .packages
        .iter()
        .filter(|package| !package.crates().is_empty() && !excluded.contains(&package.name))
        .collect();
    if selected.is_empty() {
        return Err("the workspace has no library or binary to translate".to_owned());
    }
    Ok(selected)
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
            "{} is a workspace manifest; pass --workspace or -p <package>",
            manifest.display()
        )),
    }
}

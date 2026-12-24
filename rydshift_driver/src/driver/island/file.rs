//! A file compiled alone, and the package written around it that its island is built from.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use rydshift_ir::backend::Codegen;
use rydshift_ir::island::manifest::{Unit, unit_name};

use super::super::toolchain::Toolchain;
use super::build::Cargo;
use super::program::{Program, build_islands};
use crate::driver::CrateKind;
use crate::driver::back_end::capabilities;
use crate::driver::dependencies::DependencyIslands;
use crate::driver::messages::{Artifact, resolved};
use crate::driver::tool::platforms_written;

/// Where a file compiled alone has its island built; `rydshift/compile` in the user's cache
/// directory when it is not set.
const COMPILE_DIR_ENV: &str = "RYDSHIFT_COMPILE_DIR";

/// The directory of the user's caches. It is the user's own: a directory every user can
/// write to, as the system's temporary directory can be, would let another user put a
/// package there for this build to run.
fn user_cache_dir() -> Option<PathBuf> {
    let variable = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    if cfg!(windows) {
        variable("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::home_dir().map(|home| home.join("Library").join("Caches"))
    } else {
        variable("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::home_dir().map(|home| home.join(".cache")))
    }
}

/// A file compiled alone, as a crate, and the package its island is built from: one written
/// around the file, under a directory every such build shares, with a target directory of its
/// own, as building an island empties the target's directory first.
pub(in crate::driver) struct FileCrate {
    pub file: PathBuf,
    pub crate_name: String,
    kind: CrateKind,
    /// The directory of the package written around the file.
    package: PathBuf,
}

impl FileCrate {
    /// The crate of `file`, compiled with `back_end` into `out`: compilations that differ in
    /// either may run at once, so each has a package of its own.
    pub(in crate::driver) fn of(
        file: &Path,
        kind: CrateKind,
        back_end: &str,
        out: &Path,
    ) -> Result<Self, String> {
        let file = std::fs::canonicalize(file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        let crate_name = file
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(|stem| stem.replace('-', "_"))
            .ok_or_else(|| format!("{} has no name a crate can have", file.display()))?;
        let shared = match std::env::var_os(COMPILE_DIR_ENV) {
            Some(shared) => PathBuf::from(shared),
            None => user_cache_dir()
                .ok_or_else(|| {
                    format!("rydshift: there is no cache directory to build the island of {} in: set {COMPILE_DIR_ENV}", file.display())
                })?
                .join("rydshift")
                .join("compile"),
        };
        let mut hasher = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(&file, &mut hasher);
        std::hash::Hash::hash(back_end, &mut hasher);
        std::hash::Hash::hash(out, &mut hasher);
        let package = shared.join("packages").join(format!(
            "{crate_name}-{:016x}",
            std::hash::Hasher::finish(&hasher)
        ));
        Ok(FileCrate {
            file,
            crate_name,
            kind,
            package,
        })
    }

    /// Where the analysis keeps the manifest of the file's island.
    pub(in crate::driver) fn manifests(&self) -> PathBuf {
        self.package.join("manifests")
    }

    /// Forgets the manifest of an earlier compilation of the file.
    pub(in crate::driver) fn clear_manifests(&self) -> Result<(), String> {
        let manifests = self.manifests();
        match std::fs::remove_dir_all(&manifests) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("cannot empty {}: {error}", manifests.display())),
        }
    }

    /// The package's manifest: the file as its one target, in a workspace of its own.
    fn cargo_manifest(&self) -> Result<String, String> {
        let path = self.file.display().to_string();
        // A literal string holds the path as it is, unless the path has its quote in it.
        if path.contains('\'') || path.contains('\n') {
            return Err(format!(
                "rydshift: the island of {path} is not built: its path has a quote or a line break"
            ));
        }
        let name = &self.crate_name;
        let target = match self.kind {
            CrateKind::Library => format!("[lib]\npath = '{path}'\n"),
            CrateKind::Binary => format!("[[bin]]\nname = \"{name}\"\npath = '{path}'\n"),
        };
        Ok(format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\nautobins = false\nautoexamples = false\nautotests = false\nautobenches = false\n\n{target}\n[workspace]\n"
        ))
    }

    /// Builds the island the analysis left a manifest for, if it left one, and puts it in
    /// `out`.
    pub(in crate::driver) fn build_islands(
        &self,
        toolchain: &Toolchain,
        back_end: &dyn Codegen,
        exe: &Path,
        out: &Path,
    ) -> Result<(), String> {
        let manifests = self.manifests();
        if !manifests.is_dir() {
            return Ok(());
        }
        let cargo_toml = self.package.join("Cargo.toml");
        std::fs::write(&cargo_toml, self.cargo_manifest()?)
            .map_err(|error| format!("cannot write {}: {error}", cargo_toml.display()))?;
        let target_dir = self.package.join("target");
        let arguments = vec![
            "-p".to_string(),
            self.crate_name.clone(),
            "--manifest-path".to_string(),
            cargo_toml.display().to_string(),
            "--target-dir".to_string(),
            target_dir.display().to_string(),
        ];
        let binaries = match self.kind {
            CrateKind::Library => Vec::new(),
            CrateKind::Binary => vec![self.crate_name.clone()],
        };
        let platforms = platforms_written(&capabilities(back_end)?.hosts);
        let cargo = Cargo {
            toolchain,
            back_end,
            exe,
            arguments: &arguments,
            platforms: &platforms,
            package: &self.crate_name,
            manifest_path: Some(&cargo_toml),
            target_dir: &target_dir,
            binaries: &binaries,
            jobs: None,
        };
        let unit = match self.kind {
            CrateKind::Library => Unit::Library,
            CrateKind::Binary => Unit::Binary,
        };
        let krate = Artifact {
            name: unit_name(unit, &self.crate_name),
            manifest_path: cargo_toml.clone(),
            root: resolved(&self.file)?,
            features: BTreeSet::new(),
            out_dir: PathBuf::new(),
            fresh: false,
        };
        // A single file has no dependencies.
        let program = Program {
            cargo,
            manifests: &manifests,
            crates: &[krate],
            linked: &[],
            out,
            dependencies: &DependencyIslands::default(),
        };
        build_islands(&[program], &self.package.join("islands"))
    }
}

#[cfg(test)]
mod tests {
    use super::user_cache_dir;

    #[test]
    fn the_default_directory_is_the_user_s_own() {
        let cache = user_cache_dir();
        assert!(cache.is_some(), "the user has no cache directory");
        assert!(
            cache.is_some_and(|cache| !cache.starts_with(std::env::temp_dir())),
            "the cache directory is in the temporary directory"
        );
    }
}

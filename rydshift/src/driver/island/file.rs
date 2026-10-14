//! A file compiled alone, and the package written around it that its island is built from.

use std::path::{Path, PathBuf};

use super::build::{Cargo, build_islands};
use crate::driver::CrateKind;

/// Where a file compiled alone has its island built; a directory under the system's
/// temporary directory when it is not set.
const COMPILE_DIR_ENV: &str = "RYDSHIFT_COMPILE_DIR";

/// A file compiled alone, as a crate, and the package its island is built from: one written
/// around the file, under a directory every such build shares, so that the standard library
/// for the island's target is compiled once.
pub(in crate::driver) struct FileCrate {
    pub file: PathBuf,
    pub crate_name: String,
    kind: CrateKind,
    /// The directory of the package written around the file.
    package: PathBuf,
    /// The directory every file's package and target directory are under.
    shared: PathBuf,
}

impl FileCrate {
    pub(in crate::driver) fn of(file: &Path, kind: CrateKind) -> Result<Self, String> {
        let file = std::fs::canonicalize(file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        let crate_name = file
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(|stem| stem.replace('-', "_"))
            .ok_or_else(|| format!("{} has no name a crate can have", file.display()))?;
        let shared = std::env::var_os(COMPILE_DIR_ENV).map_or_else(
            || std::env::temp_dir().join("rydshift-compile"),
            PathBuf::from,
        );
        let mut hasher = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(&file, &mut hasher);
        let package = shared.join("packages").join(format!(
            "{crate_name}-{:016x}",
            std::hash::Hasher::finish(&hasher)
        ));
        Ok(FileCrate {
            file,
            crate_name,
            kind,
            package,
            shared,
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
    pub(in crate::driver) fn build_islands(&self, exe: &Path, out: &Path) -> Result<(), String> {
        let manifests = self.manifests();
        if !manifests.is_dir() {
            return Ok(());
        }
        let cargo_toml = self.package.join("Cargo.toml");
        std::fs::write(&cargo_toml, self.cargo_manifest()?)
            .map_err(|error| format!("cannot write {}: {error}", cargo_toml.display()))?;
        let target_dir = self.shared.join("target");
        let common = vec![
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
        let cargo = Cargo {
            exe,
            common: &common,
            package: &self.crate_name,
            target_dir: &target_dir,
            binaries: &binaries,
        };
        build_islands(&cargo, &manifests, out)
    }
}

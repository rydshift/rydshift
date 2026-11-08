//! Building a crate's island: the rustc session that compiles the crate with its exports
//! written in, and the cargo run around it.

mod binary;
pub(in crate::driver) mod build;
pub(in crate::driver) mod file;
mod panics;
pub(in crate::driver) mod program;
pub(super) mod session;
mod target;
pub(in crate::driver) mod toolchain;

use std::path::Path;

use rydshift_ir::island::manifest::Manifest;

/// The directory of the manifests where the manifests of the dependencies whose island
/// functions an island holds are.
const DEPENDENCIES: &str = "dependencies";

/// The manifest the session that analysed a crate left at `path`.
fn read_manifest(path: &Path) -> Result<Manifest, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("invalid {}: {error}", path.display()))
}

/// Keeps `manifest` in `directory` for the build that follows the analysis.
pub(super) fn write_manifest(directory: &Path, manifest: &Manifest) -> Result<(), String> {
    let path = directory.join(manifest.file_name());
    let text = serde_json::to_string_pretty(manifest)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    std::fs::create_dir_all(directory)
        .and_then(|()| std::fs::write(&path, text))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

//! Building a crate's island: the rustc session that compiles the crate with its exports
//! written in, and the cargo run around it.

mod binary;
pub(in crate::driver) mod build;
pub(in crate::driver) mod cache;
mod coherence;
mod copies;
mod dep_info;
mod exports;
mod externs;
pub(in crate::driver) mod file;
mod loader;
mod panics;
mod patched;
pub(in crate::driver) mod program;
mod random;
pub(super) mod session;
mod shared;
mod system;
mod target;
pub(in crate::driver) mod toolchain;
mod units;
mod written;

use std::path::Path;

use rydshift_ir::island::manifest::Manifest;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// The directory of a program's manifests where those of its package's crates are.
const OWN: &str = "own";

/// The directory of a program's manifests where the manifests of the dependencies whose island
/// functions its islands hold are, each in one named for the crate.
const DEPENDENCIES: &str = "dependencies";

/// The directory of a program's manifests where what is written into each crate with no island of
/// its own is, each in one named for the crate: codecs of its types only it can build, which crates
/// whose islands cross them write through it.
const HOSTED: &str = "hosted";

/// What a session or a build left at `path`.
fn read_json<Value: DeserializeOwned>(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("invalid {}: {error}", path.display()))
}

/// Keeps `value` in `directory`, as the file `name`, for the build that follows the analysis.
fn write_json<Value: Serialize>(directory: &Path, name: &str, value: &Value) -> Result<(), String> {
    let path = directory.join(name);
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    std::fs::create_dir_all(directory)
        .and_then(|()| std::fs::write(&path, text))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Keeps `manifest` in `directory` for the build that follows the analysis.
pub(super) fn write_manifest(directory: &Path, manifest: &Manifest) -> Result<(), String> {
    write_json(directory, &manifest.file_name(), manifest)
}

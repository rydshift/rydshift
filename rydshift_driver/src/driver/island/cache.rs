//! What an island's target directory keeps between builds. Cargo does not see the island's settings,
//! so the directory is emptied when they change, nor what is written into a crate, so each crate
//! that would be written otherwise is removed from it, to be compiled again (`units.rs`). Every
//! other crate stays compiled, and an island of a build that stopped after it stays built.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use rydshift_ir::island::manifest::Manifest;

use super::copies::hash_copies;
use super::patched::hash_patches;
use super::units::{Expected, forget_changed};
use crate::driver::resume::remove_directory;

/// The settings an island's target directory was compiled with.
pub(super) fn island_cache_stamp(manifest: &Manifest, rust_flags: &[String]) -> String {
    let mut hasher = DefaultHasher::new();
    std::mem::discriminant(&manifest.panics).hash(&mut hasher);
    manifest.atomic_width.hash(&mut hasher);
    std::mem::discriminant(&manifest.table_group).hash(&mut hasher);
    manifest.numbering.hash(&mut hasher);
    manifest.overflow_checks.hash(&mut hasher);
    manifest.debug_assertions.hash(&mut hasher);
    rust_flags.hash(&mut hasher);
    hash_patches(&mut hasher);
    hash_copies(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Readies `kept`, an island's target directory, for a build with the settings `stamp`: emptied
/// where its settings were others, and otherwise rid of each crate that was not compiled as the
/// packages of the build `expected` is of have it.
pub(super) fn prepare_island_target_dir(
    kept: &Path,
    stamp: &str,
    expected: &[Expected<'_>],
) -> Result<(), String> {
    let stamp_file = kept.join("rydshift-settings");
    if read(&stamp_file)?.is_some_and(|existing| existing == stamp) {
        return forget_changed(kept, expected);
    }
    remove_directory(kept)?;
    std::fs::create_dir_all(kept)
        .and_then(|()| std::fs::write(&stamp_file, stamp))
        .map_err(|error| format!("cannot write {}: {error}", stamp_file.display()))
}

/// The text of `path`, where there is one.
fn read(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

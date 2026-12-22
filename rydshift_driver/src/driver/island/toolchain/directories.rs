//! Directories of an island toolchain: each made whole beside where it is kept and put in place at
//! once, copied, and the crates the standard library vendors, which the toolchain changes.

use std::path::{Path, PathBuf};

/// Puts `partial`, made whole, at `whole`. Where another build put it there first, theirs is
/// kept and `partial` is removed.
fn put_in_place(partial: &Path, whole: &Path) -> Result<(), String> {
    match std::fs::rename(partial, whole) {
        Ok(()) => Ok(()),
        Err(_) if whole.is_dir() => std::fs::remove_dir_all(partial)
            .map_err(|error| format!("cannot remove {}: {error}", partial.display())),
        Err(error) => Err(format!(
            "cannot put {} in place at {}: {error}",
            partial.display(),
            whole.display()
        )),
    }
}

/// `make`, run in a directory of its own beside `whole` and put in place there, unless `whole`
/// is already there. Where it fails, what it made is removed.
pub(super) fn made_whole(
    whole: &Path,
    make: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    if whole.is_dir() {
        return Ok(());
    }
    let mut name = whole.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".partial-{}", std::process::id()));
    let partial = whole.with_file_name(name);
    if partial.exists() {
        std::fs::remove_dir_all(&partial)
            .map_err(|error| format!("cannot remove {}: {error}", partial.display()))?;
    }
    std::fs::create_dir_all(&partial)
        .map_err(|error| format!("cannot create {}: {error}", partial.display()))?;
    match make(&partial) {
        Ok(()) => put_in_place(&partial, whole),
        Err(error) => {
            if let Err(removal) = std::fs::remove_dir_all(&partial) {
                eprintln!("warning: cannot remove {}: {removal}", partial.display());
            }
            Err(error)
        }
    }
}

/// Copies the directory `from` and everything in it to `to`.
pub(super) fn copied(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to)
        .map_err(|error| format!("cannot create {}: {error}", to.display()))?;
    let entries = std::fs::read_dir(from)
        .map_err(|error| format!("cannot read {}: {error}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", from.display()))?;
        let path = entry.path();
        let target = to.join(entry.file_name());
        let kind = entry
            .file_type()
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        if kind.is_dir() {
            copied(&path, &target)?;
        } else {
            std::fs::copy(&path, &target)
                .map_err(|error| format!("cannot copy {}: {error}", path.display()))?;
        }
    }
    Ok(())
}

/// The one version of the crate `name` that `library`, the standard library's source, vendors.
pub(super) fn vendored(library: &Path, name: &str) -> Result<PathBuf, String> {
    let vendor = library.join("vendor");
    let entries = std::fs::read_dir(&vendor)
        .map_err(|error| format!("cannot read {}: {error}", vendor.display()))?;
    let prefix = format!("{name}-");
    let mut crates = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", vendor.display()))?;
        let file_name = entry.file_name();
        // A version starts with a digit, which tells `wasip1-` from a crate named `wasip1-x`.
        if file_name
            .to_string_lossy()
            .strip_prefix(&prefix)
            .is_some_and(|version| version.starts_with(|first: char| first.is_ascii_digit()))
        {
            crates.push(entry.path());
        }
    }
    match <[PathBuf; 1]>::try_from(crates) {
        Ok([found]) => Ok(found),
        Err(crates) => Err(format!(
            "rydshift: the standard library vendors {} versions of the `{name}` crate, where the island's toolchain changes one",
            crates.len()
        )),
    }
}

/// Stops cargo holding the vendored crate at `vendored` to the checksums of its files as they
/// were, as the island's toolchain changes them.
pub(super) fn unchecked(vendored: &Path) -> Result<(), String> {
    let checksums = vendored.join(".cargo-checksum.json");
    let text = std::fs::read_to_string(&checksums)
        .map_err(|error| format!("cannot read {}: {error}", checksums.display()))?;
    let mut listed: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| format!("cannot read {}: {error}", checksums.display()))?;
    let Some(files) = listed.get_mut("files") else {
        return Err(format!("{} lists no files", checksums.display()));
    };
    *files = serde_json::Value::Object(serde_json::Map::new());
    std::fs::write(&checksums, listed.to_string())
        .map_err(|error| format!("cannot write {}: {error}", checksums.display()))
}

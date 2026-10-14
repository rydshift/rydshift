//! Where a package's library leaves its IR for the package's binaries, and where a binary finds
//! it.

use std::fs::File;
use std::io::{BufReader, BufWriter, ErrorKind};
use std::path::Path;

use rustc_middle::ty::TyCtxt;

use crate::link::{Library, LibraryRef, file_name};

/// Keeps the library of the crate `crate_name` in `directory`.
pub(super) fn write_library(
    directory: &Path,
    crate_name: &str,
    library: &LibraryRef<'_>,
) -> Result<(), String> {
    let path = directory.join(file_name(crate_name));
    std::fs::create_dir_all(directory)
        .and_then(|()| File::create(&path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
        .and_then(|file| {
            serde_json::to_writer(BufWriter::new(file), library)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))
        })
}

/// The library among the crates this one depends on that was translated in this build, when
/// one was: the library of the binary's own package.
pub(super) fn linked_library(directory: &Path, tcx: TyCtxt<'_>) -> Result<Option<Library>, String> {
    for dependency in tcx.crates(()) {
        let path = directory.join(file_name(tcx.crate_name(*dependency).as_str()));
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
        };
        return serde_json::from_reader(BufReader::new(file))
            .map(Some)
            .map_err(|error| format!("cannot read {}: {error}", path.display()));
    }
    Ok(None)
}

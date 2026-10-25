//! Where a crate leaves its IR for the crates that link it, and where they find it.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufReader, BufWriter, ErrorKind};
use std::path::Path;

use rustc_middle::ty::TyCtxt;
use rydshift_ir::island::manifest::Unit;
use rydshift_ir::link::{Library, LibraryRef, file_name};
use rydshift_ir::symbol::{CrateKey, SymbolId};
use serde::{Deserialize, Serialize};

/// Keeps the crate `key` in `directory`, for the crates that link it.
pub(super) fn write_library(
    directory: &Path,
    key: CrateKey,
    library: &LibraryRef<'_>,
) -> Result<(), String> {
    let path = directory.join(file_name(key));
    std::fs::create_dir_all(directory)
        .and_then(|()| File::create(&path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
        .and_then(|file| {
            serde_json::to_writer(BufWriter::new(file), library)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))
        })
}

/// The crates among those this one depends on, directly or not, that were analysed in this
/// build.
pub(super) fn linked_crates(directory: &Path, tcx: TyCtxt<'_>) -> Result<Vec<Library>, String> {
    let mut linked = Vec::new();
    for dependency in tcx.crates(()) {
        let key = CrateKey(tcx.stable_crate_id(*dependency).as_u64());
        linked.extend(read_library(directory, key)?);
    }
    Ok(linked)
}

/// The crate `key`, when it was kept in `directory`.
pub(super) fn read_library(directory: &Path, key: CrateKey) -> Result<Option<Library>, String> {
    let path = directory.join(file_name(key));
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    serde_json::from_reader(BufReader::new(file))
        .map(Some)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// What a crate of the package reaches of its dependencies.
#[derive(Serialize, Deserialize, Debug)]
pub(super) struct Reach {
    pub crate_name: String,
    /// Whether it is the package's library or one of its binaries.
    pub unit: Unit,
    pub symbols: BTreeSet<SymbolId>,
}

/// Keeps what the crate `key` reaches of its dependencies in `directory`, for the build that
/// generates them.
pub(super) fn write_reach(directory: &Path, key: CrateKey, reach: &Reach) -> Result<(), String> {
    let path = directory.join(format!("{:016x}.json", key.0));
    std::fs::create_dir_all(directory)
        .and_then(|()| File::create(&path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
        .and_then(|file| {
            serde_json::to_writer(BufWriter::new(file), reach)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))
        })
}

/// What each crate of the package whose reach is kept in `directory` reaches.
pub(super) fn read_reach(directory: &Path) -> Result<Vec<Reach>, String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("cannot read {}: {error}", directory.display())),
    };
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    paths.sort();
    let mut reaches = Vec::with_capacity(paths.len());
    for path in paths {
        let file = File::open(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let reach: Reach = serde_json::from_reader(BufReader::new(file))
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        reaches.push(reach);
    }
    Ok(reaches)
}

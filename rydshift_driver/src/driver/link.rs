//! Where a crate leaves its IR for the crates that link it, and where they find it.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufWriter, ErrorKind};
use std::path::{Path, PathBuf};

use rustc_middle::ty::TyCtxt;
use rydshift_ir::capacity::StringCapacity;
use rydshift_ir::island::manifest::{Unit, unit_name};
use rydshift_ir::link::{LinkedParts, read_library};
use rydshift_ir::symbol::{CrateKey, SymbolId};
use serde::{Deserialize, Serialize};

/// The crates among those this one depends on, directly or not, that were analysed in this
/// build.
pub(super) fn linked_crates(directory: &Path, tcx: TyCtxt<'_>) -> Result<Vec<LinkedParts>, String> {
    let mut linked = Vec::new();
    for dependency in tcx.crates(()) {
        let key = CrateKey(tcx.stable_crate_id(*dependency).as_u64());
        if let Some(library) = read_library(directory, key)? {
            linked.push(library.into_linked()?);
        }
    }
    Ok(linked)
}

/// What a crate of the package reaches of its dependencies.
#[derive(Serialize, Deserialize, Debug)]
pub(super) struct Reach {
    pub crate_name: String,
    /// Whether it is the package's library or one of its binaries.
    pub unit: Unit,
    pub symbols: BTreeSet<SymbolId>,
    /// The published translations it links whose island functions its island holds.
    pub published_islands: Vec<CrateKey>,
    /// Where the back end puts the crate's island, which holds its dependencies' island
    /// functions too.
    pub island_file: Option<PathBuf>,
    /// What the crate decided of strings' capacity, from its code and the crates it links.
    pub string_capacity: StringCapacity,
    /// What its code and the crates it links say of it, whatever the build told it.
    pub read_capacity: StringCapacity,
}

/// Keeps what a crate of the package reaches of its dependencies in `directory`, for the build that
/// generates them, in place of what the same crate reached when cargo compiled it otherwise.
pub(super) fn write_reach(directory: &Path, reach: &Reach) -> Result<(), String> {
    let path = directory.join(format!("{}.json", unit_name(reach.unit, &reach.crate_name)));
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
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let reach: Reach = serde_json::from_slice(&bytes)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        reaches.push(reach);
    }
    Ok(reaches)
}

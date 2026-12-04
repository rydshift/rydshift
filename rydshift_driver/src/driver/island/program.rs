//! Which islands the crates of a package get, and what each holds: a library's its own island
//! functions and those of the dependencies it reaches, a binary's the program's.

use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{
    Hosted, Injection, Manifest, Position, Unit, manifest_file_name, merge_records,
};

use super::build::{Built, Cargo, build_or_leave_out};
use super::{DEPENDENCIES, HOSTED, read_json, write_json, write_manifest};
use crate::driver::dependencies::DependencyIslands;

/// Builds the island of every crate the analysis left a manifest for in `manifests`, and
/// puts each beside the code generated in `out`. A library's island is its own, and holds the
/// island functions of the dependencies it reaches; a binary's is the program's, and holds
/// the library's too.
pub(in crate::driver) fn build_islands(
    cargo: &Cargo<'_>,
    manifests: &Path,
    out: &Path,
    dependencies: &DependencyIslands,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(manifests) {
        Ok(entries) => entries,
        // No crate of the package has an island.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", manifests.display())),
    };
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<PathBuf>, std::io::Error>>()
        .map_err(|error| format!("cannot read {}: {error}", manifests.display()))?;
    // The dependencies' manifests are in a directory of their own.
    paths.retain(|path| path.is_file());
    paths.sort();
    let mut read = paths
        .iter()
        .map(|path| read_json(path))
        .collect::<Result<Vec<Manifest>, String>>()?;
    let mut dependency_manifests = dependencies.manifests.clone();
    let hosted = host(&mut read, &mut dependency_manifests)?;
    for manifest in &read {
        write_manifest(manifests, manifest)?;
    }
    for manifest in &dependency_manifests {
        write_manifest(&manifests.join(DEPENDENCIES), manifest)?;
    }
    let hosted_manifests = manifests.join(HOSTED);
    match std::fs::remove_dir_all(&hosted_manifests) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "cannot empty {}: {error}",
                hosted_manifests.display()
            ));
        }
    }
    for written in &hosted {
        write_json(
            &hosted_manifests,
            &manifest_file_name(Unit::Library, &written.crate_name),
            written,
        )?;
    }
    let held_of = |unit: Unit, name: &str| -> Vec<&Manifest> {
        let held = dependencies.held.get(&(unit, name.to_owned()));
        dependency_manifests
            .iter()
            .filter(|manifest| held.is_some_and(|held| held.contains(&manifest.crate_name)))
            .collect()
    };
    let library = read.iter().find(|manifest| manifest.unit == Unit::Library);
    let mut islands: Vec<(Built<'_>, Vec<&Manifest>)> = Vec::new();
    if let Some(library) = library {
        let mut held = held_of(Unit::Library, &library.crate_name);
        held.push(library);
        islands.push((Built::Library, held));
    }
    let mut linked = Vec::new();
    for binary in read.iter().filter(|manifest| manifest.unit == Unit::Binary) {
        let target = cargo
            .binaries
            .iter()
            .find(|target| target.replace('-', "_") == binary.crate_name)
            .ok_or_else(|| {
                format!(
                    "rydshift: the package has no binary target for the crate `{}`",
                    binary.crate_name
                )
            })?;
        // The library is linked into the binary's island whether or not the binary uses
        // it: a program's island holds every island function of the program.
        let built = match library {
            Some(library) => {
                let mut built = binary.clone();
                built.injections.push(Injection {
                    file: built.root.clone(),
                    position: Position::End,
                    source: format!("extern crate {} as _;", library.crate_name),
                });
                write_manifest(manifests, &built)?;
                built
            }
            None => binary.clone(),
        };
        linked.push((target.as_str(), binary, built));
    }
    for (target, binary, built) in &linked {
        let held: Vec<&Manifest> = held_of(Unit::Binary, &binary.crate_name)
            .into_iter()
            .chain(library)
            .chain([built])
            .collect();
        islands.push((Built::Binary(target), held));
    }
    for (built, held) in &islands {
        build_or_leave_out(cargo, manifests, built, held, out)?;
    }
    Ok(())
}

/// Merges what each crate's island writes into linked crates into the manifest of each such
/// crate that has an island of its own, among the package's `own` and its `dependencies`, and
/// gives what is written into each other crate.
fn host(own: &mut [Manifest], dependencies: &mut [Manifest]) -> Result<Vec<Hosted>, String> {
    let all: Vec<Hosted> = own
        .iter()
        .chain(dependencies.iter())
        .flat_map(|manifest| manifest.hosted.iter().cloned())
        .collect();
    let mut alone: Vec<Hosted> = Vec::new();
    for written in all {
        let with_island = own
            .iter_mut()
            .chain(dependencies.iter_mut())
            .find(|manifest| {
                manifest.unit == Unit::Library && manifest.crate_name == written.crate_name
            });
        match with_island {
            Some(manifest) => merge_records(&mut manifest.records, &written.records)?,
            None => match alone
                .iter_mut()
                .find(|known| known.crate_name == written.crate_name)
            {
                Some(known) => merge_records(&mut known.records, &written.records)?,
                None => alone.push(written),
            },
        }
    }
    Ok(alone)
}

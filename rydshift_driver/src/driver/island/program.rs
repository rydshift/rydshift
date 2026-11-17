//! Which islands the crates of a package get, and what each holds: a library's its own island
//! functions and those of the dependencies it reaches, a binary's the program's.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rydshift_ir::backend::IslandTarget;
use rydshift_ir::island::manifest::{Injection, Manifest, Position, Unit, held_target};

use super::build::{Built, Cargo, build_or_leave_out, clean_dependencies};
use super::{DEPENDENCIES, read_manifest, write_manifest};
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
    let dependency_manifests = manifests.join(DEPENDENCIES);
    for (_, manifest) in &dependencies.manifests {
        write_manifest(&dependency_manifests, manifest)?;
    }
    let held_of = |unit: Unit, name: &str| -> Vec<&Manifest> {
        let held = dependencies.held.get(&(unit, name.to_owned()));
        dependencies
            .manifests
            .iter()
            .map(|(_, manifest)| manifest)
            .filter(|manifest| held.is_some_and(|held| held.contains(&manifest.crate_name)))
            .collect()
    };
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
    let read = paths
        .iter()
        .map(|path| read_manifest(path))
        .collect::<Result<Vec<Manifest>, String>>()?;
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
    // What is written into a dependency is compiled once for each target an island is
    // compiled for, by the first island of that target.
    let targets: BTreeMap<&str, (&IslandTarget, u64)> = islands
        .iter()
        .filter_map(|(_, held)| Some((held_target(held)?, held.last()?.atomic_width)))
        .map(|(target, width)| (target.triple.as_str(), (target, width)))
        .collect();
    for (target, width) in targets.values() {
        clean_dependencies(cargo, target, *width)?;
    }
    for (built, held) in &islands {
        build_or_leave_out(cargo, manifests, built, held, out)?;
    }
    Ok(())
}

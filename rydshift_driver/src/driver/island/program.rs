//! Which islands the crates of a package get, and what each holds: a library's its own island
//! functions and those of the dependencies it reaches, a binary's the program's.

use std::path::Path;

use rydshift_ir::island::manifest::{Injection, Manifest, Position, Unit};

use super::build::{Built, Cargo, build_or_leave_out};
use super::shared::{Group, Own, groups};
use super::{own_manifests, write_manifest};
use crate::driver::dependencies::DependencyIslands;

/// A package whose islands are built: its crates are one program with what they reach.
pub(in crate::driver) struct Program<'build> {
    pub cargo: Cargo<'build>,
    /// Where the analysis left a manifest for each of its crates that has an island.
    pub manifests: &'build Path,
    /// Where its generated code is, beside which its islands are put.
    pub out: &'build Path,
    pub dependencies: &'build DependencyIslands,
}

/// Builds the island of every crate of `programs`, which share a target directory, and puts each
/// beside its generated code. `shared` is where the sessions that compile them are told what is
/// written into each crate.
pub(in crate::driver) fn build_islands(
    programs: &[Program<'_>],
    shared: &Path,
) -> Result<(), String> {
    for group in groups(programs)? {
        group.write(shared)?;
        for own in &group.packages {
            build_own(own, &group, shared)?;
        }
    }
    Ok(())
}

/// Builds the islands of one package of `group`. A library's island is its own, and holds the
/// island functions of the dependencies it reaches; a binary's is the program's, and holds the
/// library's too.
fn build_own(own: &Own<'_>, group: &Group<'_>, shared: &Path) -> Result<(), String> {
    let Program {
        cargo,
        out,
        dependencies,
        ..
    } = own.program;
    let manifests = own_manifests(shared, cargo.package);
    let held_of = |unit: Unit, name: &str| -> Vec<&Manifest> {
        dependencies
            .held
            .get(&(unit, name.to_owned()))
            .into_iter()
            .flatten()
            .filter_map(|held| group.dependencies.get(held))
            .collect()
    };
    let library = own
        .manifests
        .iter()
        .find(|manifest| manifest.unit == Unit::Library);
    let mut islands: Vec<(Built<'_>, Vec<&Manifest>)> = Vec::new();
    if let Some(library) = library {
        let mut held = held_of(Unit::Library, &library.crate_name);
        held.push(library);
        islands.push((Built::Library, held));
    }
    let mut linked = Vec::new();
    for binary in own
        .manifests
        .iter()
        .filter(|manifest| manifest.unit == Unit::Binary)
    {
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
                write_manifest(&manifests, &built)?;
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
        build_or_leave_out(cargo, shared, built, held, out)?;
    }
    Ok(())
}

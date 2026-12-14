//! What is written into the crates the islands of a build share. Each package's islands hold its own
//! crates and what they reach of their dependencies; a dependency several packages link as cargo
//! compiled it once is compiled once into their islands, with everything any of them has written
//! into it, and an island exports of it only what it holds (`exports.rs`). One that packages have
//! with other features is another crate, and has written into it what those that link it write.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{
    Hosted, Injection, Manifest, Position, Unit, merge_records, unit_name,
};

use super::program::Program;
use super::{DEPENDENCIES, HOSTED, OWN, read_json, write_json, write_manifest};

/// A package's islands, with how each crate they hold is compiled.
pub(super) struct Own<'build> {
    pub program: &'build Program<'build>,
    /// Its own crates that have islands.
    pub crates: Vec<Manifest>,
    /// The dependencies with island functions any package reaches.
    dependencies: Vec<Manifest>,
    /// The dependencies with no island of their own that codecs are written into.
    hosted: Vec<Hosted>,
}

/// What is written into a crate that packages of the build link.
#[derive(Default)]
struct Shared {
    dependency: Option<Manifest>,
    hosted: Option<Hosted>,
}

impl Shared {
    /// Writes into the crate what `hosted` says, with what others do.
    fn host(&mut self, hosted: Hosted) -> Result<(), String> {
        match &mut self.hosted {
            Some(known) => {
                known.tuples.extend(hosted.tuples);
                merge_records(&mut known.records, &hosted.records)
            }
            None => {
                self.hosted = Some(hosted);
                Ok(())
            }
        }
    }

    /// Has the codecs written into a crate that has an island be written with its own.
    fn settle(&mut self) -> Result<(), String> {
        if let Some(manifest) = &mut self.dependency
            && let Some(hosted) = self.hosted.take()
        {
            manifest.tuples.extend(hosted.tuples);
            merge_records(&mut manifest.records, &hosted.records)?;
        }
        Ok(())
    }
}

impl<'build> Own<'build> {
    /// Reads how the analysis says the islands of `program` are built.
    fn of(program: &'build Program<'build>) -> Result<Own<'build>, String> {
        let failed =
            |error: std::io::Error| format!("cannot read {}: {error}", program.manifests.display());
        let mut paths = match std::fs::read_dir(program.manifests) {
            Ok(entries) => entries
                .map(|entry| entry.map(|entry| entry.path()).map_err(failed))
                .collect::<Result<Vec<PathBuf>, String>>()?,
            // No crate of the package has an island.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(failed(error)),
        };
        paths.sort();
        let mut crates = paths
            .iter()
            .map(|path| read_json(path))
            .collect::<Result<Vec<Manifest>, String>>()?;
        link_library(&mut crates);
        Ok(Own {
            program,
            crates,
            dependencies: Vec::new(),
            hosted: Vec::new(),
        })
    }

    /// Has what the package's crates and the dependencies they reach write into other crates be in
    /// `written`, by the directory of the unit the analysis has of each.
    fn write_into(&mut self, written: &mut BTreeMap<&'build Path, Shared>) -> Result<(), String> {
        let program = self.program;
        for manifest in &program.dependencies.manifests {
            let unit = program.linked_crate(&manifest.crate_name, &manifest.root)?;
            // What was generated of it is each package's own.
            written
                .entry(unit)
                .or_default()
                .dependency
                .get_or_insert_with(|| Manifest {
                    output: Vec::new(),
                    ..manifest.clone()
                });
        }
        let hosted: Vec<Hosted> = self
            .crates
            .iter()
            .chain(&program.dependencies.manifests)
            .flat_map(|manifest| manifest.hosted.iter().cloned())
            .collect();
        for into in hosted {
            // What the package's crates write into one of its own crates is the package's.
            let within = self.crates.iter_mut().find(|manifest| {
                manifest.unit == Unit::Library
                    && manifest.crate_name == into.crate_name
                    && manifest.root == into.root
            });
            match within {
                Some(manifest) => {
                    manifest.tuples.extend(into.tuples);
                    merge_records(&mut manifest.records, &into.records)?;
                }
                None => written
                    .entry(program.linked_crate(&into.crate_name, &into.root)?)
                    .or_default()
                    .host(into)?,
            }
        }
        Ok(())
    }

    /// Takes what `written` says of the crates the package links.
    fn take(&mut self, written: &BTreeMap<&'build Path, Shared>) {
        for linked in self.program.linked {
            if let Some(shared) = written.get(linked.out_dir.as_path()) {
                self.dependencies.extend(shared.dependency.clone());
                self.hosted.extend(shared.hosted.clone());
            }
        }
    }

    /// The dependencies whose island functions the island of the package's crate `name` holds.
    pub(super) fn held(&self, unit: Unit, name: &str) -> Vec<&Manifest> {
        let held = self.program.dependencies.held.get(&(unit, name.to_owned()));
        self.dependencies
            .iter()
            .filter(|manifest| held.is_some_and(|held| held.contains(&manifest.crate_name)))
            .collect()
    }

    /// Leaves in `directory` what the sessions that compile the package's islands read.
    pub(super) fn write(&self, directory: &Path) -> Result<(), String> {
        for manifest in &self.crates {
            write_manifest(&directory.join(OWN), manifest)?;
        }
        // Two versions of a crate have one name.
        let named = |within: &str, crate_name: &str| {
            directory
                .join(within)
                .join(unit_name(Unit::Library, crate_name))
        };
        for (index, manifest) in self.dependencies.iter().enumerate() {
            let within = named(DEPENDENCIES, &manifest.crate_name);
            write_json(&within, &format!("{index}.json"), manifest)?;
        }
        for (index, into) in self.hosted.iter().enumerate() {
            let within = named(HOSTED, &into.crate_name);
            write_json(&within, &format!("{index}.json"), into)?;
        }
        Ok(())
    }
}

/// Has each binary of `crates`, a package's, link the package's library whether or not it uses it:
/// a program's island holds every island function of the program.
fn link_library(crates: &mut [Manifest]) {
    let library = crates
        .iter()
        .find(|manifest| manifest.unit == Unit::Library)
        .map(|manifest| manifest.crate_name.clone());
    let Some(library) = library else {
        return;
    };
    for binary in crates
        .iter_mut()
        .filter(|manifest| manifest.unit == Unit::Binary)
    {
        binary.injections.push(Injection {
            file: binary.root.clone(),
            position: Position::End,
            source: format!("extern crate {library} as _;"),
        });
    }
}

/// The islands of `programs`, whose crates have written into them what every one of the programs
/// writes there.
pub(super) fn shared<'build>(
    programs: &'build [Program<'build>],
) -> Result<Vec<Own<'build>>, String> {
    let mut packages = programs
        .iter()
        .map(Own::of)
        .collect::<Result<Vec<Own<'build>>, String>>()?;
    let mut written = BTreeMap::new();
    for own in &mut packages {
        own.write_into(&mut written)?;
    }
    for into in written.values_mut() {
        into.settle()?;
    }
    for own in &mut packages {
        own.take(&written);
    }
    Ok(packages)
}

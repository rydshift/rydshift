//! What is written into the crates the islands of a build share. Each package's islands hold its own
//! crates and what they reach of their dependencies; a dependency several packages reach is
//! compiled once, with everything any of them has written into it, and an island exports of it
//! only what it holds (`exports.rs`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{Hosted, Manifest, Unit, manifest_file_name, merge_records};

use super::program::Program;
use super::{DEPENDENCIES, HOSTED, own_manifests, read_json, write_json, write_manifest};
use crate::driver::resume::remove_directory;

/// A package's islands, with how each of its crates' is built.
pub(super) struct Own<'build> {
    pub program: &'build Program<'build>,
    pub manifests: Vec<Manifest>,
}

/// Packages whose islands agree on every crate they share.
#[derive(Default)]
pub(super) struct Group<'build> {
    pub packages: Vec<Own<'build>>,
    /// The dependencies with island functions, by name, compiled into the islands that hold them.
    pub dependencies: BTreeMap<String, Manifest>,
    /// The crates with no island of their own that others write codecs into, by name.
    hosted: BTreeMap<String, Hosted>,
}

impl Own<'_> {
    /// Reads how the analysis says the islands of `program` are built.
    fn of<'build>(program: &'build Program<'build>) -> Result<Own<'build>, String> {
        let entries = match std::fs::read_dir(program.manifests) {
            Ok(entries) => entries,
            // No crate of the package has an island.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Own {
                    program,
                    manifests: Vec::new(),
                });
            }
            Err(error) => {
                return Err(format!(
                    "cannot read {}: {error}",
                    program.manifests.display()
                ));
            }
        };
        let mut paths = entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<PathBuf>, std::io::Error>>()
            .map_err(|error| format!("cannot read {}: {error}", program.manifests.display()))?;
        paths.sort();
        let manifests = paths
            .iter()
            .map(|path| read_json(path))
            .collect::<Result<Vec<Manifest>, String>>()?;
        Ok(Own { program, manifests })
    }
}

/// `manifest`, a dependency's, as every package that reaches the dependency has it: what was
/// generated of it is each package's own.
fn as_shared(manifest: &Manifest) -> Manifest {
    Manifest {
        output: Vec::new(),
        ..manifest.clone()
    }
}

impl<'build> Group<'build> {
    /// Adds the islands of `own`, or gives them back where they write into another crate of a name
    /// than those here do, or otherwise into the same one: an island's crates are known by name.
    fn take(&mut self, mut own: Own<'build>) -> Result<Result<(), Own<'build>>, String> {
        let dependencies: Vec<Manifest> = own
            .program
            .dependencies
            .manifests
            .iter()
            .map(as_shared)
            .collect();
        // What the package's crates write into one of its own crates is the package's.
        let mut hosted: Vec<Hosted> = Vec::new();
        let written: Vec<Hosted> = own
            .manifests
            .iter()
            .chain(&dependencies)
            .flat_map(|manifest| manifest.hosted.iter().cloned())
            .collect();
        for into in written {
            let within = own.manifests.iter_mut().find(|manifest| {
                manifest.unit == Unit::Library && manifest.crate_name == into.crate_name
            });
            match within {
                Some(manifest) => merge_records(&mut manifest.records, &into.records)?,
                None => hosted.push(into),
            }
        }
        if !self.agrees(&dependencies, &hosted) {
            return Ok(Err(own));
        }
        for manifest in dependencies {
            self.dependencies
                .entry(manifest.crate_name.clone())
                .or_insert(manifest);
        }
        for into in hosted {
            match self.hosted.get_mut(&into.crate_name) {
                Some(known) => merge_records(&mut known.records, &into.records)?,
                None => {
                    self.hosted.insert(into.crate_name.clone(), into);
                }
            }
        }
        self.packages.push(own);
        Ok(Ok(()))
    }

    /// Whether `dependencies` and what is written into `hosted` are of the crates the group has by
    /// their names, the dependencies compiled as the group's are.
    fn agrees(&self, dependencies: &[Manifest], hosted: &[Hosted]) -> bool {
        let root_of = |name: &str| {
            self.dependencies
                .get(name)
                .map(|known| &known.root)
                .or_else(|| self.hosted.get(name).map(|known| &known.root))
        };
        dependencies.iter().all(
            |manifest| match self.dependencies.get(&manifest.crate_name) {
                Some(known) => known == manifest,
                None => root_of(&manifest.crate_name).is_none_or(|root| *root == manifest.root),
            },
        ) && hosted
            .iter()
            .all(|into| root_of(&into.crate_name).is_none_or(|root| *root == into.root))
    }

    /// Has the codecs written into a dependency that has an island be written with its own, once
    /// every package is here.
    fn settle(&mut self) -> Result<(), String> {
        for (name, manifest) in &mut self.dependencies {
            if let Some(into) = self.hosted.remove(name) {
                merge_records(&mut manifest.records, &into.records)?;
            }
        }
        Ok(())
    }

    /// Leaves in `directory`, emptied, what the sessions that compile the group's islands read.
    pub(super) fn write(&self, directory: &Path) -> Result<(), String> {
        remove_directory(directory)?;
        for own in &self.packages {
            let within = own_manifests(directory, own.program.cargo.package);
            for manifest in &own.manifests {
                write_manifest(&within, manifest)?;
            }
        }
        for manifest in self.dependencies.values() {
            write_manifest(&directory.join(DEPENDENCIES), manifest)?;
        }
        for (name, into) in &self.hosted {
            write_json(
                &directory.join(HOSTED),
                &manifest_file_name(Unit::Library, name),
                into,
            )?;
        }
        Ok(())
    }
}

/// The islands of `programs`, in as few groups as agree on the crates they share.
pub(super) fn groups<'build>(
    programs: &'build [Program<'build>],
) -> Result<Vec<Group<'build>>, String> {
    let mut groups: Vec<Group<'build>> = Vec::new();
    for program in programs {
        let mut left = Some(Own::of(program)?);
        for group in &mut groups {
            let Some(own) = left.take() else {
                break;
            };
            left = group.take(own)?.err();
        }
        if let Some(own) = left {
            let mut alone = Group::default();
            // A group of none agrees with any.
            if alone.take(own)?.is_ok() {
                groups.push(alone);
            }
        }
    }
    for group in &mut groups {
        group.settle()?;
    }
    Ok(groups)
}

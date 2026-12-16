//! Which islands the crates of a package get, and what each holds: a library's its own island
//! functions and those of the dependencies it reaches, a binary's the program's.

use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{Manifest, Unit, unit_name};

use super::build::{Built, Cargo, build_or_leave_out};
use super::shared::{Own, shared};
use super::units::Expected;
use super::written::{Role, sessions, written_hash};
use crate::driver::dependencies::DependencyIslands;
use crate::driver::messages::Artifact;
use crate::driver::resume::remove_directory;

/// A package whose islands are built: its crates are one program with what they reach.
pub(in crate::driver) struct Program<'build> {
    pub cargo: Cargo<'build>,
    /// Where the analysis left a manifest for each of its crates that has an island.
    pub manifests: &'build Path,
    /// Its crates, as they were analysed.
    pub crates: &'build [Artifact],
    /// The crates it links, as they were analysed.
    pub linked: &'build [Artifact],
    /// Where its generated code is, beside which its islands are put.
    pub out: &'build Path,
    pub dependencies: &'build DependencyIslands,
}

impl Program<'_> {
    /// The directory of the unit the analysis has of the library `name` whose root is `root`, which
    /// the package links.
    pub(super) fn linked_crate(&self, name: &str, root: &Path) -> Result<&Path, String> {
        let kept = unit_name(Unit::Library, name);
        self.linked
            .iter()
            .find(|linked| linked.name == kept && linked.root == root)
            .map(|linked| linked.out_dir.as_path())
            .ok_or_else(|| {
                format!(
                    "rydshift: cargo says nothing of the crate `{name}`, which `{}` writes into an island; this is a bug in rydshift",
                    self.cargo.package
                )
            })
    }

    /// Where in `shared` the sessions that compile the package's islands read what is written into
    /// each crate.
    fn within(&self, shared: &Path) -> PathBuf {
        shared.join(self.cargo.package)
    }

    /// How its islands have each crate compiled, as what `shared` has for it says.
    fn expected(&self, shared: &Path) -> Result<Vec<Expected<'_>>, String> {
        let manifests = self.within(shared);
        let sessions = sessions(self.cargo.platforms);
        let own = self
            .crates
            .iter()
            .map(|linked| (Role::Package, Some(self.cargo.package), linked));
        let others = self
            .linked
            .iter()
            .map(|linked| (Role::Dependency, None, linked));
        own.chain(others)
            .map(|(role, package, linked)| {
                Ok(Expected {
                    package,
                    island: self.cargo.package,
                    linked,
                    written: written_hash(&manifests, role, &linked.name, &linked.root, &sessions)?,
                })
            })
            .collect()
    }
}

/// Builds the island of every crate of `programs`, which share a target directory, and puts each
/// beside its generated code. `directory` is where the sessions that compile them are told what is
/// written into each crate.
pub(in crate::driver) fn build_islands(
    programs: &[Program<'_>],
    directory: &Path,
) -> Result<(), String> {
    let packages = shared(programs)?;
    remove_directory(directory)?;
    let mut expected = Vec::new();
    for own in &packages {
        own.write(&own.program.within(directory))?;
        expected.extend(own.program.expected(directory)?);
    }
    for own in &packages {
        build_own(own, &expected, directory)?;
    }
    Ok(())
}

/// Builds the islands of the package of `own`. A library's island is its own, and holds the island
/// functions of the dependencies it reaches; a binary's is the program's, and holds the library's
/// too.
fn build_own(own: &Own<'_>, expected: &[Expected<'_>], directory: &Path) -> Result<(), String> {
    let Program { cargo, out, .. } = own.program;
    let manifests = own.program.within(directory);
    let library = own
        .crates
        .iter()
        .find(|manifest| manifest.unit == Unit::Library);
    let mut islands: Vec<(Built<'_>, Vec<&Manifest>)> = Vec::new();
    for manifest in &own.crates {
        let mut held = own.held(manifest.unit, &manifest.crate_name);
        let built = match manifest.unit {
            Unit::Library => Built::Library,
            Unit::Binary => {
                held.extend(library);
                let target = cargo
                    .binaries
                    .iter()
                    .find(|target| target.replace('-', "_") == manifest.crate_name)
                    .ok_or_else(|| {
                        format!(
                            "rydshift: the package has no binary target for the crate `{}`",
                            manifest.crate_name
                        )
                    })?;
                Built::Binary(target)
            }
        };
        held.push(manifest);
        islands.push((built, held));
    }
    islands.sort_by_key(|(built, _)| matches!(built, Built::Binary(_)));
    for (built, held) in &islands {
        build_or_leave_out(cargo, &manifests, expected, built, held, out)?;
    }
    Ok(())
}

//! What a build that packages a library does once the library is analysed: it checks that each
//! dependency the library uses is published, and writes what the back end describes the package
//! to its registry with, and the entry to add to the registry.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use rydshift_ir::Origin;
use rydshift_ir::backend::{Codegen, Package, REGISTRY_ENTRY};
use rydshift_ir::decisions::Chosen;
use rydshift_ir::link::{Failure, ItemPath, read_library};
use rydshift_ir::places::PublishedAddressed;
use rydshift_ir::symbol::CrateKey;
use serde::{Deserialize, Serialize};

use super::link::read_reach;
use super::registry::{Generator, Published, entry_text};

/// What the session of a packaged library keeps for the build.
#[derive(Serialize, Deserialize, Debug)]
pub(super) struct Kept {
    /// What its functions keep of shared references, for its registry entry.
    pub addressed: PublishedAddressed,
    /// Its items the package does not have.
    pub absent: Vec<ItemPath>,
    /// The features it is built with.
    pub features: Vec<String>,
    /// Why each item the package does not have is not in it.
    pub failures: Vec<Failure>,
    /// The files generated for it, relative to the package.
    pub files: Vec<PathBuf>,
}

/// A library a build packaged.
pub(super) struct Packaged<'build> {
    /// The library's crate, as rustc names it.
    pub crate_name: &'build str,
    /// The package's name in the output language's registry.
    pub name: &'build str,
    pub version: &'build str,
    pub license: Option<&'build str>,
    /// What generated code imports the package by, where the build says.
    pub specifier: Option<&'build str>,
    /// The back end that generated it, which describes it to its registry.
    pub back_end: &'build dyn Codegen,
    pub links: &'build Path,
    pub reach: &'build Path,
    /// Where the library's session kept what it says of the package.
    pub packaged: &'build Path,
    pub out: &'build Path,
    /// What the translation shares with the programs that import it.
    pub interface: Chosen,
    /// The back end that generated it, and by which conventions.
    pub generator: Generator<'build>,
}

pub(super) fn finish(packaged: &Packaged<'_>) -> Result<(), String> {
    let unpublished = unpublished(packaged)?;
    if !unpublished.is_empty() {
        let names: Vec<String> = unpublished.iter().map(|name| format!("`{name}`")).collect();
        return Err(format!(
            "rydshift: a package imports its dependencies from their packages, and the registry has no published translation of {} that `{}` uses: publish each first, and add its entry to the registry",
            names.join(", "),
            packaged.crate_name
        ));
    }
    let text = std::fs::read_to_string(packaged.packaged).map_err(|error| {
        format!(
            "rydshift: the library was not packaged: cannot read {}: {error}",
            packaged.packaged.display()
        )
    })?;
    let kept: Kept = serde_json::from_str(&text)
        .map_err(|error| format!("cannot read {}: {error}", packaged.packaged.display()))?;
    for failure in &kept.failures {
        for diagnostic in &failure.diagnostics {
            eprintln!(
                "note: `{}` is not in the package: {}\n  --> {}",
                failure.path, diagnostic.message, diagnostic.location
            );
        }
    }
    let described = packaged.back_end.package(&Package {
        name: packaged.name,
        version: packaged.version,
        license: packaged.license,
        files: &kept.files,
    })?;
    for file in &described.files {
        write(&packaged.out.join(&file.path), &file.code)?;
    }
    let entry = entry_text(&Published {
        name: packaged.crate_name,
        version: packaged.version,
        features: &kept.features,
        specifier: packaged.specifier.unwrap_or(&described.specifier),
        absent: &kept.absent,
        interface: &packaged.interface,
        generator: packaged.generator,
        addressed: &kept.addressed,
    })?;
    write(&packaged.out.join(REGISTRY_ENTRY), &entry)?;
    print!("{entry}");
    Ok(())
}

/// The crates the library uses that the registry has no published translation of.
fn unpublished(packaged: &Packaged<'_>) -> Result<BTreeSet<String>, String> {
    let crates: BTreeSet<CrateKey> = read_reach(packaged.reach)?
        .into_iter()
        .flat_map(|reach| reach.symbols)
        .map(|symbol| symbol.krate)
        .collect();
    let mut unpublished = BTreeSet::new();
    for key in crates {
        if let Some(library) = read_library(packaged.links, key)?
            && matches!(library.origin, Origin::Dependency { .. })
        {
            unpublished.insert(library.name);
        }
    }
    Ok(unpublished)
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    path.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, text))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

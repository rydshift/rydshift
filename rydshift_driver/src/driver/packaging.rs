//! What a build that packages a library does once the library is analysed: it checks that each
//! dependency the library uses is published, and writes the package's `jsr.json` and the entry
//! to add to the registry.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rydshift_ir::Origin;
use rydshift_ir::decisions::Chosen;
use rydshift_ir::link::{Failure, ItemPath};
use rydshift_ir::symbol::CrateKey;
use serde::{Deserialize, Serialize};

use super::link::{read_library, read_reach};
use super::registry::{Generator, Published, entry_text};

/// What the session of a packaged library keeps for the build.
#[derive(Serialize, Deserialize, Debug)]
pub(super) struct Kept {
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
    /// The package's name on JSR.
    pub name: &'build str,
    pub version: &'build str,
    /// What generated code imports the package by.
    pub specifier: &'build str,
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

/// `jsr.json`.
#[derive(Serialize)]
struct JsrManifest<'packaged> {
    name: &'packaged str,
    version: &'packaged str,
    exports: BTreeMap<String, String>,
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
    let manifest = JsrManifest {
        name: packaged.name,
        version: packaged.version,
        exports: exports(&kept.files),
    };
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|error| format!("cannot write jsr.json: {error}"))?;
    write(&packaged.out.join("jsr.json"), &json)?;
    let entry = entry_text(&Published {
        name: packaged.crate_name,
        version: packaged.version,
        features: &kept.features,
        specifier: packaged.specifier,
        absent: &kept.absent,
        interface: &packaged.interface,
        generator: packaged.generator,
    })?;
    write(&packaged.out.join("registry.toml"), &entry)?;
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

/// What the package exports: each module file, by its path without the extension, and the
/// root module as the package itself.
fn exports(files: &[PathBuf]) -> BTreeMap<String, String> {
    files
        .iter()
        .filter(|file| file.extension().is_some_and(|extension| extension == "ts"))
        .map(|file| {
            let written = file.to_string_lossy().replace('\\', "/");
            let key = match written.strip_suffix(".ts") {
                Some("index") => ".".to_owned(),
                Some(path) => format!("./{path}"),
                None => format!("./{written}"),
            };
            (key, format!("./{written}"))
        })
        .collect()
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    path.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, text))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::exports;

    #[test]
    fn the_root_module_is_the_package_and_every_other_its_path() {
        let files = [
            PathBuf::from("index.ts"),
            PathBuf::from("shapes.ts"),
            PathBuf::from("a/b.ts"),
            PathBuf::from("codec.wasm"),
        ];
        assert_eq!(
            exports(&files),
            BTreeMap::from([
                (".".to_owned(), "./index.ts".to_owned()),
                ("./a/b".to_owned(), "./a/b.ts".to_owned()),
                ("./shapes".to_owned(), "./shapes.ts".to_owned()),
            ])
        );
    }
}

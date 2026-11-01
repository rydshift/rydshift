//! The dependencies a build imports, published or generated under `deps/<directory>/`, compiled
//! before the library and each after the ones it imports.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::check::swift_files;
use crate::paths::{DEPS, dependency_module, package_module};

/// A dependency's Swift module, and the files it is compiled from.
pub(super) struct Dependency {
    pub(super) module: String,
    pub(super) files: Vec<PathBuf>,
}

/// The modules each of `files` imports.
fn imported(files: &[PathBuf]) -> Result<BTreeSet<String>, String> {
    let mut modules = BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        for line in text.lines() {
            if let Some(module) = line.strip_prefix("import ") {
                modules.insert(module.trim().to_owned());
            }
        }
    }
    Ok(modules)
}

/// Each published or generated dependency of the build in `out`, each after those it imports.
pub(super) fn dependencies(
    out: &Path,
    packages: &[(String, PathBuf)],
) -> Result<Vec<Dependency>, String> {
    let directory = out.join(DEPS);
    let mut pending = Vec::new();
    for (specifier, package) in packages {
        let files: Vec<PathBuf> = swift_files(package)?
            .into_iter()
            .filter(|file| file.file_name().and_then(|name| name.to_str()) != Some("Package.swift"))
            .collect();
        let imports = imported(&files)?;
        pending.push((package_module(specifier), files, imports));
    }
    if directory.is_dir() {
        let listing = std::fs::read_dir(&directory)
            .map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
        for entry in listing {
            let path = entry
                .map_err(|error| format!("cannot list {}: {error}", directory.display()))?
                .path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if path.is_dir() {
                let files = swift_files(&path)?;
                let imports = imported(&files)?;
                pending.push((dependency_module(name), files, imports));
            }
        }
    }
    pending.sort_by(|first, second| first.0.cmp(&second.0));
    let modules: BTreeSet<String> = pending
        .iter()
        .map(|(module, _, _)| module.clone())
        .collect();
    let mut ordered: Vec<Dependency> = Vec::new();
    while !pending.is_empty() {
        let placed: BTreeSet<&str> = ordered
            .iter()
            .map(|dependency| dependency.module.as_str())
            .collect();
        // One whose imports of other dependencies are all compiled already.
        let Some(position) = pending.iter().position(|(module, _, imports)| {
            imports.iter().all(|import| {
                import == module || !modules.contains(import) || placed.contains(import.as_str())
            })
        }) else {
            return Err(format!(
                "the dependencies {} import each other",
                pending
                    .iter()
                    .map(|(module, _, _)| module.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        };
        let (module, files, _) = pending.remove(position);
        ordered.push(Dependency { module, files });
    }
    Ok(ordered)
}

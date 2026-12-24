//! What a build keeps of the analysis an earlier one did in the same directory, finished or
//! stopped anywhere: a crate is analysed again only where what it depends on changed. What the
//! analysis is valid for is recorded beside the directory before any crate is analysed there, so
//! whatever cargo says is done in it was done under that record.
//!
//! The dependencies are held to one stamp and each package to another: a dependency's session
//! generates nothing, so a rebuilt back end leaves its IR as it is. Each crate of a package keeps
//! what it generates and how its island is built in the package's directory, and cargo says which
//! of them are still what their sources say. The packages of a workspace are analysed in one
//! directory, each as the package and, where another depends on it, as a dependency, which are
//! units of their own to cargo (`roles.rs`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::pipeline::settled::Told;

/// What the analysis in a directory was done under.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
struct Record {
    /// The stamp of every crate's analysis.
    analysis: String,
    /// The packages whose crates were analysed as the package's, and not as a dependency's, by
    /// name.
    packages: BTreeMap<String, PackageRecord>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
struct PackageRecord {
    stamp: String,
    /// What its crates are told the program decides.
    told: Told,
}

/// The analysis in a build's directory.
pub(super) struct Analysis {
    directory: PathBuf,
    /// Where the record is. The directory is cargo's, and cargo cleans only one it made itself.
    file: PathBuf,
    record: Record,
}

impl Analysis {
    /// The analysis in `directory` for the target `host` under `stamp`: what is there when it
    /// was done under that stamp, and nothing otherwise.
    pub(super) fn open(directory: &Path, host: &str, stamp: &str) -> Result<Analysis, String> {
        let file = directory.with_extension("json");
        let mut analysis = Analysis {
            directory: directory.to_path_buf(),
            record: Record {
                analysis: stamp.to_owned(),
                packages: BTreeMap::new(),
            },
            file,
        };
        if let Some(record) = read(&analysis.file)?
            && record.analysis == stamp
        {
            analysis.record = record;
            return Ok(analysis);
        }
        // The record goes first: one that outlived part of what it is of would vouch for it.
        remove_file(&analysis.file)?;
        for cleared in [directory.join(host), analysis.links(), analysis.packages()] {
            remove_directory(&cleared)?;
        }
        analysis.write()?;
        Ok(analysis)
    }

    /// Where each crate keeps its IR for the crates that link it.
    pub(super) fn links(&self) -> PathBuf {
        self.directory.join("links")
    }

    /// Where each package's crates keep what they make.
    fn packages(&self) -> PathBuf {
        self.directory.join("packages")
    }

    /// Where the crates of the package `name` keep what they make.
    pub(super) fn package(&self, name: &str) -> PackageFiles {
        PackageFiles {
            directory: self.packages().join(name),
        }
    }

    /// Readies the directory for the crates of the package `name` under `stamp`, and gives what
    /// they are told: what those already analysed there were, and otherwise `told`. `clean` has cargo forget the package's crates.
    pub(super) fn ready_package(
        &mut self,
        name: &str,
        stamp: &str,
        told: Told,
        clean: &dyn Fn(&str) -> Result<(), String>,
    ) -> Result<Told, String> {
        if let Some(package) = self.record.packages.get(name)
            && package.stamp == stamp
        {
            return Ok(package.told.clone());
        }
        self.restart_package(name, stamp, &told, clean)?;
        Ok(told)
    }

    /// Has every crate of the package `name` analysed again, told `told`.
    pub(super) fn restart_package(
        &mut self,
        name: &str,
        stamp: &str,
        told: &Told,
        clean: &dyn Fn(&str) -> Result<(), String>,
    ) -> Result<(), String> {
        // A record that outlived part of what it is of would vouch for it.
        self.record.packages.remove(name);
        self.write()?;
        clean(name)?;
        remove_directory(&self.package(name).directory)?;
        self.record.packages.insert(
            name.to_owned(),
            PackageRecord {
                stamp: stamp.to_owned(),
                told: told.clone(),
            },
        );
        self.write()
    }

    /// Writes the record whole or not at all.
    fn write(&self) -> Result<(), String> {
        let text = serde_json::to_string(&self.record)
            .map_err(|error| format!("cannot write {}: {error}", self.file.display()))?;
        let written = self.file.with_extension("json.new");
        self.file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&written, text))
            .and_then(|()| std::fs::rename(&written, &self.file))
            .map_err(|error| format!("cannot write {}: {error}", self.file.display()))
    }
}

/// What the crates of a package keep of their analysis, in a directory of the package's own.
pub(super) struct PackageFiles {
    directory: PathBuf,
}

impl PackageFiles {
    /// The package's directory.
    pub(super) fn directory(&self) -> &Path {
        &self.directory
    }

    /// Where each crate keeps how its island is built.
    pub(super) fn manifests(&self) -> PathBuf {
        self.directory.join("manifests")
    }

    /// Where each crate says what it reaches of its dependencies.
    pub(super) fn reach(&self) -> PathBuf {
        self.directory.join("reach")
    }

    /// Where each crate keeps its generated code, in a directory of its own.
    pub(super) fn generated(&self) -> PathBuf {
        self.directory.join("generated")
    }

    /// Where the build says what its crates' sessions are told.
    pub(super) fn told(&self) -> PathBuf {
        self.directory.join("told.json")
    }

    /// Where a library packaged to publish says what the package has.
    pub(super) fn packaged(&self) -> PathBuf {
        self.directory.join("packaged.json")
    }
}

/// The record at `file`. One that cannot be understood is of another rydshift, and vouches for
/// nothing.
fn read(file: &Path) -> Result<Option<Record>, String> {
    match std::fs::read_to_string(file) {
        Ok(text) => match serde_json::from_str(&text) {
            Ok(record) => Ok(Some(record)),
            Err(error) => {
                eprintln!(
                    "note: every crate is analysed again: {} cannot be read: {error}",
                    file.display()
                );
                Ok(None)
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("cannot read {}: {error}", file.display())),
    }
}

/// Writes `told`, what the sessions of a package's crates are told, where `file` is.
pub(super) fn write_told(file: &Path, told: &Told) -> Result<(), String> {
    let text = serde_json::to_string(told)
        .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
    file.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(file, text))
        .map_err(|error| format!("cannot write {}: {error}", file.display()))
}

/// What the build wrote at `file` that a crate's session is told.
pub(super) fn read_told(file: &Path) -> Result<Told, String> {
    let text = std::fs::read_to_string(file)
        .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot read {}: {error}", file.display()))
}

/// Copies every file under `from` to the same place under `to`, where there is a `from`.
pub(super) fn copy_files(from: &Path, to: &Path) -> Result<(), String> {
    let entries = match std::fs::read_dir(from) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", from.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", from.display()))?;
        let (source, destination) = (entry.path(), to.join(entry.file_name()));
        let kind = entry
            .file_type()
            .map_err(|error| format!("cannot read {}: {error}", source.display()))?;
        if kind.is_dir() {
            copy_files(&source, &destination)?;
            continue;
        }
        std::fs::create_dir_all(to)
            .and_then(|()| std::fs::copy(&source, &destination))
            .map_err(|error| format!("cannot write {}: {error}", destination.display()))?;
    }
    Ok(())
}

/// Puts what each crate of the package generated, each in a directory of its own under
/// `generated`, together in `out`.
pub(super) fn place_generated(generated: &Path, out: &Path) -> Result<(), String> {
    let entries = match std::fs::read_dir(generated) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", generated.display())),
    };
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot read {}: {error}", generated.display()))?;
        copy_files(&entry.path(), out)?;
    }
    Ok(())
}

pub(super) fn remove_directory(directory: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(directory) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot empty {}: {error}", directory.display())),
    }
}

pub(super) fn remove_file(file: &Path) -> Result<(), String> {
    match std::fs::remove_file(file) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", file.display())),
    }
}

#[cfg(test)]
mod tests;

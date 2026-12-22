//! What rustc reads an island's crate through: its source files from disk, with what the
//! manifest writes into them, and the files it serves that are not on disk.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustc_span::source_map::{FileLoader, RealFileLoader};
use rydshift_ir::island::manifest::{Injection, SourceFile, inject};

use super::patched::{self, Numbered};
use super::system::AnalysedSystem;
use super::toolchain::libc_constants;

/// Reads source files from disk, writes into the ones the manifest names, and serves the
/// files it lists that are not on disk.
pub(super) struct Loader {
    /// What is written into each file, by the file as it is found on disk.
    injections: BTreeMap<PathBuf, Vec<Injection>>,
    /// The source of each file that is not on disk, by where it would be.
    files: BTreeMap<PathBuf, String>,
    /// What is replaced in each file of a crate whose WASI code the island patches.
    pub(super) replaced: BTreeMap<PathBuf, Vec<(&'static str, &'static str, usize)>>,
    /// The files of the `libc` crate that take the island's numbering, where the crate is it.
    pub(super) numbered: Option<Numbered>,
    /// The system a crate of the program's own was analysed for, which its source reads.
    pub(super) system: Option<AnalysedSystem>,
}

impl Loader {
    /// The loader of a crate whose root module is the file `root`, with `injections` written
    /// into it and `files` served, whose root rustc is given as `given`. The analysis knows the
    /// root by its resolved path, and rustc looks for the modules a root declares beside the
    /// path it is given, which is another where the root is a symbolic link.
    pub(super) fn new(
        root: &Path,
        written: Vec<Injection>,
        served: &[SourceFile],
        given: Option<&Path>,
    ) -> Self {
        let mut injections: BTreeMap<PathBuf, Vec<Injection>> = BTreeMap::new();
        for injection in written {
            injections
                .entry(injection.file.clone())
                .or_default()
                .push(injection);
        }
        let beside = given
            .and_then(Path::parent)
            .and_then(|directory| std::fs::canonicalize(directory).ok());
        let files = served
            .iter()
            .map(|file| {
                let path = match (
                    &beside,
                    root.parent()
                        .and_then(|directory| file.path.strip_prefix(directory).ok()),
                ) {
                    (Some(beside), Some(relative)) => beside.join(relative),
                    (None, _) | (_, None) => file.path.clone(),
                };
                (path, file.source.clone())
            })
            .collect();
        Loader {
            injections,
            files,
            replaced: BTreeMap::new(),
            numbered: None,
            system: None,
        }
    }

    /// The source of the file at `path` when it is one of those that are not on disk. Such
    /// a file is found by the directory that is: rustc names it by the path it was given the
    /// crate's root by, which need not be the one the manifest has.
    fn served(&self, path: &Path) -> Option<&String> {
        let absolute = RealFileLoader.current_directory().ok()?.join(path);
        let mut missing = Vec::new();
        let mut existing = absolute.as_path();
        let found = loop {
            match std::fs::canonicalize(existing) {
                Ok(found) => break found,
                Err(_) => {
                    missing.push(existing.file_name()?);
                    existing = existing.parent()?;
                }
            }
        };
        self.files.get(
            &missing
                .iter()
                .rev()
                .fold(found, |path, part| path.join(part)),
        )
    }
}

impl FileLoader for Loader {
    fn file_exists(&self, path: &Path) -> bool {
        self.served(path).is_some() || RealFileLoader.file_exists(path)
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        if let Some(source) = self.served(path) {
            return Ok(source.clone());
        }
        let text = RealFileLoader.read_file(path)?;
        let file = std::fs::canonicalize(path)?;
        let text = match &self.system {
            Some(system) => system.reading(text),
            None => text,
        };
        let text = match self.injections.get(&file) {
            Some(injections) => inject(text, injections)
                .map_err(|misplaced| io::Error::other(format!("rydshift: {misplaced}")))?,
            None => text,
        };
        let text = match &self.numbered {
            Some(numbered) if numbered.files.contains(&file) => {
                libc_constants(&text, &numbered.values)
            }
            Some(_) | None => text,
        };
        match self.replaced.get(&file) {
            Some(edits) => {
                let package = format!(
                    "{} {}",
                    std::env::var("CARGO_PKG_NAME").unwrap_or_default(),
                    std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
                );
                patched::replaced(text, &package, &file, edits).map_err(io::Error::other)
            }
            None => Ok(text),
        }
    }

    fn read_binary_file(&self, path: &Path) -> io::Result<Arc<[u8]>> {
        RealFileLoader.read_binary_file(path)
    }

    fn current_directory(&self) -> io::Result<PathBuf> {
        RealFileLoader.current_directory()
    }
}

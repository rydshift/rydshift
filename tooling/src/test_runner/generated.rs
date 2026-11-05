//! The generated code of each module and binary of a suite's plain build whose translated run
//! last matched the native one, kept beside the record of failures, which the snapshots of
//! generated code are taken of (`tests/generated.rs`): what fails parity has none kept. A run
//! replaces what it covered and keeps the rest, as the failures' record does, so a targeted run,
//! which builds its package's output afresh, leaves the rest as its last run wrote it.

use std::fs;
use std::path::{Path, PathBuf};

use rydshift_ir::plugin::conformance::Layout;

use super::arguments::RunnerError;
use super::process::remove_directory;
use super::record::{Part, Record};

/// Where `back_end`'s kept code is: a directory of each package's, laid out as its output is.
pub(super) fn path(root: &Path, back_end: &str) -> PathBuf {
    Record::path(root, back_end).with_extension("generated")
}

/// A module or binary of a plain build: the directory its file is in, from the output, and the
/// stem of its file, which the files of the modules nested in it and a directory of its own
/// share.
struct Target {
    directory: PathBuf,
    stem: String,
}

impl Target {
    fn of(file: &Path) -> Result<Self, RunnerError> {
        let (Some(directory), Some(stem)) = (file.parent(), file.file_stem()) else {
            return Err(RunnerError::Message(format!(
                "{} names no file of a directory",
                file.display()
            )));
        };
        let Some(stem) = stem.to_str() else {
            return Err(RunnerError::Message(format!(
                "{} has a name that is not UTF-8",
                file.display()
            )));
        };
        Ok(Self {
            directory: directory.to_path_buf(),
            stem: stem.to_owned(),
        })
    }

    /// The targets `record` names of plain builds, each by its package.
    fn plain(record: &Record, layout: &Layout) -> Result<Vec<(String, Self)>, RunnerError> {
        let origin = Path::new("");
        let modules = record
            .modules
            .iter()
            .filter(|(part, _)| part.variant.is_none())
            .map(|(part, module)| (part, layout.module_file(origin, module)));
        let binaries = record
            .binaries
            .iter()
            .filter(|(part, _)| part.variant.is_none())
            .map(|(part, binary)| (part, layout.binary_file(origin, binary)));
        modules
            .chain(binaries)
            .map(|(part, file): (&Part, PathBuf)| Ok((part.package.clone(), Self::of(&file)?)))
            .collect()
    }
}

/// Takes a run into the code kept at `store`: drops what the run covered of plain builds, then
/// copies in, from the output of each package's plain build (`output`), what passed.
pub(super) fn take_in(
    store: &Path,
    layout: &Layout,
    covered: &Record,
    passed: &Record,
    output: impl Fn(&str) -> PathBuf,
) -> Result<(), RunnerError> {
    for part in covered.wholes.iter().filter(|part| part.variant.is_none()) {
        remove_directory(&store.join(&part.package))?;
    }
    for (package, target) in Target::plain(covered, layout)? {
        let kept = store.join(&package).join(&target.directory);
        for entry in entries(&kept, &target.stem, Selected::Everything)? {
            remove_entry(&entry)?;
        }
    }
    for (package, target) in Target::plain(passed, layout)? {
        let built = output(&package).join(&target.directory);
        let found = entries(&built, &target.stem, Selected::Source(&layout.extension))?;
        if found.is_empty() {
            return Err(RunnerError::Message(format!(
                "{package}'s `{}` passed, but {} holds no code of it",
                target.stem,
                built.display()
            )));
        }
        let kept = store.join(&package).join(&target.directory);
        for entry in found {
            let Some(name) = entry.file_name() else {
                return Err(RunnerError::Message(format!(
                    "{} names no file",
                    entry.display()
                )));
            };
            copy_entry(&entry, &kept.join(name), &layout.extension)?;
        }
    }
    Ok(())
}

/// Whether `path` is a file of generated code, by the layout's `extension`: what a build writes
/// beside it, as an island's library, is not.
fn is_source(path: &Path, extension: &str) -> bool {
    path.extension().is_some_and(|written| written == extension)
}

/// Which of a target's entries are asked for.
#[derive(Clone, Copy)]
enum Selected<'layout> {
    /// All of them: what the store keeps of the target, which a run replaces.
    Everything,
    /// Its generated code, by the layout's extension.
    Source(&'layout str),
}

impl Selected<'_> {
    fn holds(self, path: &Path) -> bool {
        match self {
            Selected::Everything => true,
            Selected::Source(extension) => is_source(path, extension),
        }
    }
}

/// What of `directory` is the target whose file's stem is `stem`: its file, each nested module's
/// file (`<stem>.<…>`), and a directory of its own. None where `directory` does not exist.
fn entries(
    directory: &Path,
    stem: &str,
    selected: Selected<'_>,
) -> Result<Vec<PathBuf>, RunnerError> {
    let listing = match fs::read_dir(directory) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(RunnerError::io(
                format!("failed to list {}", directory.display()),
                error,
            ));
        }
    };
    let prefix = format!("{stem}.");
    let mut entries = Vec::new();
    for entry in listing {
        let entry = entry.map_err(|error| {
            RunnerError::io(format!("failed to list {}", directory.display()), error)
        })?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return Err(RunnerError::Message(format!(
                "{} holds a file whose name is not UTF-8: {}",
                directory.display(),
                name.display()
            )));
        };
        let path = entry.path();
        if (name == stem && path.is_dir()) || (name.starts_with(&prefix) && selected.holds(&path)) {
            entries.push(path);
        }
    }
    entries.sort();
    Ok(entries)
}

fn remove_entry(path: &Path) -> Result<(), RunnerError> {
    if path.is_dir() {
        return remove_directory(path);
    }
    fs::remove_file(path)
        .map_err(|error| RunnerError::io(format!("failed to remove {}", path.display()), error))
}

/// Copies the file or directory at `from` to `to`, replacing what is there, and of a directory
/// only its generated code.
fn copy_entry(from: &Path, to: &Path, extension: &str) -> Result<(), RunnerError> {
    if from.is_dir() {
        remove_directory(to)?;
        fs::create_dir_all(to).map_err(|error| {
            RunnerError::io(format!("failed to create {}", to.display()), error)
        })?;
        let listing = fs::read_dir(from).map_err(|error| {
            RunnerError::io(format!("failed to list {}", from.display()), error)
        })?;
        for entry in listing {
            let entry = entry.map_err(|error| {
                RunnerError::io(format!("failed to list {}", from.display()), error)
            })?;
            let path = entry.path();
            if path.is_dir() || is_source(&path, extension) {
                copy_entry(&path, &to.join(entry.file_name()), extension)?;
            }
        }
        return Ok(());
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            RunnerError::io(format!("failed to create {}", parent.display()), error)
        })?;
    }
    fs::copy(from, to).map(drop).map_err(|error| {
        RunnerError::io(
            format!("failed to copy {} to {}", from.display(), to.display()),
            error,
        )
    })
}

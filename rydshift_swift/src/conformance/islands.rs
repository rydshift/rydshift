//! What a build with islands hands `swiftc`: the C module of each crate whose code calls into
//! an island, and the archive of island functions each program links.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths::ISLAND_MODULE_MAP;

/// The island modules of a build's output.
pub(super) struct Islands {
    /// Each directory of the output that holds a crate's C module, in order.
    modules: Vec<PathBuf>,
}

/// Each directory under `directory` that holds a module map, `directory` too.
fn module_directories(directory: &Path, found: &mut Vec<PathBuf>) -> Result<(), String> {
    if directory.join(ISLAND_MODULE_MAP).is_file() {
        found.push(directory.to_path_buf());
    }
    let listing = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
    for entry in listing {
        let path = entry
            .map_err(|error| format!("cannot list {}: {error}", directory.display()))?
            .path();
        if path.is_dir() {
            module_directories(&path, found)?;
        }
    }
    Ok(())
}

impl Islands {
    /// The C modules the output in `out` has, each crate's that calls into an island.
    pub(super) fn of(out: &Path) -> Result<Islands, String> {
        let mut modules = Vec::new();
        if out.is_dir() {
            module_directories(out, &mut modules)?;
        }
        modules.sort();
        Ok(Islands { modules })
    }

    /// Has `command` find every crate's C module, which generated code imports.
    pub(super) fn include(&self, command: &mut Command) {
        for module in &self.modules {
            command.arg("-I").arg(module);
        }
    }
}

/// Links the island the program `command` makes calls: `own`, a binary's, which holds the
/// library's and the dependencies' island functions too, else the library's at `library`. What
/// rustc links a static library with on macOS (`-lSystem -lc -lm`) is libSystem, as `swiftc` is.
pub(super) fn link(command: &mut Command, own: Option<&Path>, library: &Path) {
    let island = own
        .filter(|archive| archive.is_file())
        .or_else(|| Some(library).filter(|archive| archive.is_file()));
    if let Some(island) = island {
        command.arg(island);
    }
}

/// Where the island of the library `krate` of the output in `out` is: beside its root file.
pub(super) fn library_archive(out: &Path, krate: &str) -> PathBuf {
    out.join(format!("{krate}.island.a"))
}

/// Where the island of the binary `binary` of the output in `out` is: beside its root file.
pub(super) fn binary_archive(out: &Path, binary: &str) -> PathBuf {
    out.join("bin").join(format!("{binary}.island.a"))
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::{binary_archive, library_archive, link};

    fn linked(command: &Command) -> Vec<String> {
        command
            .get_args()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_program_links_one_island_or_none() {
        let out = std::env::temp_dir().join(format!("rydshift-islands-{}", std::process::id()));
        let library = library_archive(&out, "tool");
        let binary = binary_archive(&out, "run");
        assert_eq!(library, out.join("tool.island.a"));
        assert_eq!(binary, out.join("bin").join("run.island.a"));
        let mut none = Command::new("swiftc");
        link(&mut none, Some(&binary), &library);
        assert!(linked(&none).is_empty());
        let made = std::fs::create_dir_all(out.join("bin"))
            .and_then(|()| std::fs::write(&library, b"!<arch>\n"));
        assert!(made.is_ok(), "cannot write {}", library.display());
        let mut from_library = Command::new("swiftc");
        link(&mut from_library, Some(&binary), &library);
        assert_eq!(
            linked(&from_library).first().map(String::as_str),
            library.to_str()
        );
        let written = std::fs::write(&binary, b"!<arch>\n");
        assert!(written.is_ok(), "cannot write {}", binary.display());
        let mut own = Command::new("swiftc");
        link(&mut own, Some(&binary), &library);
        let arguments = linked(&own);
        assert_eq!(arguments.first().map(String::as_str), binary.to_str());
        assert!(
            !arguments
                .iter()
                .any(|argument| Some(argument.as_str()) == library.to_str())
        );
        let removed = std::fs::remove_dir_all(&out);
        assert!(removed.is_ok(), "cannot remove {}", out.display());
    }
}

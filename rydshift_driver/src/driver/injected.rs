//! The source of a crate analysed with the island values its classification found
//! (`docs/whitepaper/generic-islands.md`): the crate as it is, with their module written at the
//! end of its root.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustc_session::config::Input;
use rustc_span::source_map::{FileLoader, RealFileLoader};

/// Reads source files from disk, and writes `module` at the end of the crate's root.
pub(super) struct Appending {
    root: PathBuf,
    module: String,
}

impl Appending {
    /// The loader of the crate whose root `input` names, or none where it is not a file.
    pub(super) fn new(input: &Input, module: String) -> Option<Self> {
        match input {
            Input::File(path) => Some(Appending {
                root: std::fs::canonicalize(path).unwrap_or_else(|_| path.clone()),
                module,
            }),
            Input::Str { .. } | Input::DocTestStr { .. } => None,
        }
    }
}

impl FileLoader for Appending {
    fn file_exists(&self, path: &Path) -> bool {
        RealFileLoader.file_exists(path)
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        let mut text = RealFileLoader.read_file(path)?;
        if std::fs::canonicalize(path)? == self.root {
            text.push_str(&self.module);
        }
        Ok(text)
    }

    fn read_binary_file(&self, path: &Path) -> io::Result<Arc<[u8]>> {
        RealFileLoader.read_binary_file(path)
    }

    fn current_directory(&self) -> io::Result<PathBuf> {
        RealFileLoader.current_directory()
    }
}

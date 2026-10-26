//! How a back end's output is checked and run against Rust's: what the conformance runner asks
//! of a plugin, which answers through its `conformance` commands
//! (`<plugin> conformance <command> ...`): `describe` prints a `Description` as JSON, `prepare`
//! readies what the output runs on, `check` prints a `CheckReport` of what is wrong with a build's
//! output, `run-entry` and `run-binary` run it as the process the runner compares, and
//! `identical` prints what differs between a build and the same build opted in to islands.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What the runner must know of a back end's output.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Description {
    pub layout: Layout,
    /// What the output prints before the message of a panic that ends its process.
    pub panic_header: String,
    /// How an entry of a fixture module is named in the output.
    pub entries: EntryNames,
    /// The suites built a second time with a decision set away from its default.
    pub strategies: Vec<Strategy>,
    /// Whether a build opted in to islands, of a package with nothing that needs one, is to be
    /// held to the build that did not.
    pub identity: bool,
}

/// Where a crate's modules are written.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    /// The extension of a module's file.
    pub extension: String,
    /// The names a top-level module takes one more underscore in place of, without its own.
    pub reserved: Vec<String>,
}

impl Layout {
    /// The file the top-level library module `module` is written to under `output`.
    pub fn module_file(&self, output: &Path, module: &str) -> PathBuf {
        let reserved = self
            .reserved
            .iter()
            .any(|name| name == module.trim_end_matches('_'));
        let name = if reserved {
            format!("{module}_")
        } else {
            module.to_owned()
        };
        output.join(format!("{name}.{}", self.extension))
    }

    /// The file the binary `binary`'s root module is written to under `output`.
    pub fn binary_file(&self, output: &Path, binary: &str) -> PathBuf {
        output
            .join("bin")
            .join(format!("{binary}.{}", self.extension))
    }
}

/// How an entry, a function of a fixture module, is named in the output.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryNames {
    /// As Rust names it.
    Snake,
    /// `panic_case_overflow` as `panicCaseOverflow`.
    Camel,
}

impl EntryNames {
    /// The name the entry `entry` has in the output.
    pub fn name(self, entry: &str) -> String {
        match self {
            EntryNames::Snake => entry.to_owned(),
            EntryNames::Camel => {
                let mut output = String::new();
                let mut uppercase = false;
                for character in entry.chars() {
                    if character == '_' {
                        uppercase = true;
                    } else if uppercase {
                        output.extend(character.to_uppercase());
                        uppercase = false;
                    } else {
                        output.push(character);
                    }
                }
                output
            }
        }
    }
}

/// A suite built a second time with `settings` as its `rydshift.toml`, its output checked and
/// run with `options`, which are the back end's own.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Strategy {
    pub package: String,
    /// What the build's output and reports are named for.
    pub suffix: String,
    pub settings: String,
    pub options: Vec<String>,
}

/// What is wrong with a build's output, by the fixture module or binary it is in, and what is
/// in none.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct CheckReport {
    pub per_module: BTreeMap<String, Vec<String>>,
    pub per_binary: BTreeMap<String, Vec<String>>,
    pub global: Vec<String>,
}

/// Every file a build wrote under `directory`, by its path from there.
pub fn written(directory: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let mut found = BTreeMap::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        let listing = std::fs::read_dir(&current)
            .map_err(|error| format!("cannot list {}: {error}", current.display()))?;
        for entry in listing {
            let path = entry
                .map_err(|error| format!("cannot list {}: {error}", current.display()))?
                .path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let content = std::fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let relative = path.strip_prefix(directory).unwrap_or(&path).to_path_buf();
            found.insert(relative, content);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{EntryNames, Layout};

    #[test]
    fn a_module_named_as_what_is_reserved_has_one_more_underscore() {
        let layout = Layout {
            extension: "ts".to_owned(),
            reserved: vec!["index".to_owned(), "bin".to_owned(), "deps".to_owned()],
        };
        let out = Path::new("out");
        assert_eq!(
            layout.module_file(out, "numbers"),
            PathBuf::from("out/numbers.ts")
        );
        assert_eq!(
            layout.module_file(out, "index"),
            PathBuf::from("out/index_.ts")
        );
        assert_eq!(
            layout.module_file(out, "bin_"),
            PathBuf::from("out/bin__.ts")
        );
        assert_eq!(
            layout.module_file(out, "deps"),
            PathBuf::from("out/deps_.ts")
        );
        assert_eq!(
            layout.binary_file(out, "tool"),
            PathBuf::from("out/bin/tool.ts")
        );
    }

    #[test]
    fn an_entry_is_named_as_the_output_names_it() {
        assert_eq!(
            EntryNames::Camel.name("panic_case_overflow"),
            "panicCaseOverflow"
        );
        assert_eq!(
            EntryNames::Snake.name("panic_case_overflow"),
            "panic_case_overflow"
        );
    }
}

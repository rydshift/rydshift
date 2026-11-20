//! How a back end's output is checked and run against Rust's: what the conformance runner asks
//! of a plugin, which answers through its `conformance` commands
//! (`<plugin> conformance <command> ...`): `describe` prints a `Description` as JSON, `prepare`
//! readies what the output runs on, `check` prints a `CheckReport` of what is wrong with a build's
//! output, `run-entry` and `run-binary` run it as the process the runner compares, and
//! `identical` prints what differs between a build and the same build opted in to islands.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};

use crate::facility::Facility;
use crate::host::HostPlatform;
use crate::need::Need;

/// What the runner must know of a back end's output.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Description {
    pub layout: Layout,
    /// Whether panic reports include their source locations.
    pub locations: PanicLocations,
    /// What the output prints before the message of a panic that ends its process.
    pub panic_header: String,
    /// How an entry of a fixture module is named in the output.
    pub entries: EntryNames,
    /// The suites built a second time with a decision set away from its default.
    pub strategies: Vec<Strategy>,
    /// Whether a build opted in to islands, of a package with nothing that needs one, is to be
    /// held to the build that did not.
    pub identity: bool,
    /// The decisions it declares of its own, by key: a suite built with another back end's is
    /// not built.
    pub decisions: BTreeSet<String>,
    /// The platforms whose bindings the output calls: a suite of another's is not built.
    pub reaches: BTreeSet<HostPlatform>,
    /// The needs it expresses: a suite of what only those that express it can build is not built.
    pub expresses: BTreeSet<Need>,
    /// The facilities of the system its output reaches: a suite of one it has none of is not
    /// built.
    pub facilities: BTreeSet<Facility>,
}

/// Whether a back end reports the source location of a panic.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PanicLocations {
    Reported,
    Omitted,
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
    /// The suites built with it, by package.
    pub packages: Vec<String>,
    /// What the build's output and reports are named for.
    pub suffix: String,
    pub settings: String,
    pub options: Vec<String>,
    pub run: StrategyRun,
    /// What the build decides of strings' capacity: a program that reads it holds its
    /// strings otherwise in some back ends, which a suite is built a second time to hold to.
    #[serde(default)]
    pub string_capacity: crate::capacity::StringCapacity,
}

/// What is done with a strategy's build once it compiles.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StrategyRun {
    /// Its output is checked, and its entries and binaries run against Rust's.
    Run,
    /// Its output is only checked: it is for a platform the machine running the suite is not.
    Check,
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

/// What a conformance command is told, as the runner writes it.
#[derive(Default, Debug)]
pub struct Arguments {
    pub root: Option<PathBuf>,
    pub out: Option<PathBuf>,
    /// The library crate the output is of.
    pub krate: Option<String>,
    pub modules: Vec<String>,
    /// The private modules the fixture modules share, which every build of the suite has.
    pub shared: Vec<String>,
    pub binaries: Vec<String>,
    /// Each entry of the modules the output is checked for, by its module.
    pub cases: Vec<(String, String)>,
    /// Each published package the output imports: its specifier and where it was packaged.
    pub packages: Vec<(String, PathBuf)>,
    /// The options of the strategy the output was built with.
    pub options: Vec<String>,
    pub file: Option<PathBuf>,
    pub module: Option<String>,
    pub entry: Option<String>,
    pub panic_file: Option<PathBuf>,
    pub plain: Option<PathBuf>,
    pub islands: Option<PathBuf>,
}

impl Arguments {
    pub fn parse(arguments: &[String]) -> Result<Arguments, String> {
        let mut parsed = Arguments::default();
        let mut rest = arguments.iter();
        while let Some(argument) = rest.next() {
            let mut value = || {
                rest.next()
                    .cloned()
                    .ok_or_else(|| format!("{argument} needs a value"))
            };
            match argument.as_str() {
                "--root" => parsed.root = Some(PathBuf::from(value()?)),
                "--out" => parsed.out = Some(PathBuf::from(value()?)),
                "--crate" => parsed.krate = Some(value()?),
                "--module" => {
                    let module = value()?;
                    parsed.modules.push(module.clone());
                    parsed.module = Some(module);
                }
                "--binary" => parsed.binaries.push(value()?),
                "--shared" => parsed.shared.push(value()?),
                "--case" => {
                    let written = value()?;
                    let (module, entry) = written
                        .split_once("::")
                        .ok_or_else(|| format!("`{written}` is not <module>::<entry>"))?;
                    parsed.cases.push((module.to_owned(), entry.to_owned()));
                }
                "--package" => {
                    let written = value()?;
                    let (specifier, directory) = written
                        .split_once('=')
                        .ok_or_else(|| format!("`{written}` is not <specifier>=<directory>"))?;
                    parsed
                        .packages
                        .push((specifier.to_owned(), PathBuf::from(directory)));
                }
                "--option" => parsed.options.push(value()?),
                "--file" => parsed.file = Some(PathBuf::from(value()?)),
                "--entry" => parsed.entry = Some(value()?),
                "--panic-file" => parsed.panic_file = Some(PathBuf::from(value()?)),
                "--plain" => parsed.plain = Some(PathBuf::from(value()?)),
                "--islands" => parsed.islands = Some(PathBuf::from(value()?)),
                other => return Err(format!("unknown argument `{other}`")),
            }
        }
        Ok(parsed)
    }

    pub fn root(&self) -> Result<&Path, String> {
        required(self.root.as_deref(), "--root")
    }
}

/// What a command was given for `name`, which it needs.
pub fn required<'value, T: ?Sized>(
    value: Option<&'value T>,
    name: &str,
) -> Result<&'value T, String> {
    value.ok_or_else(|| format!("{name} is required"))
}

/// A back end's answers to the conformance runner.
pub trait Conformance {
    /// What the runner must know of the back end's output.
    fn describe(&self) -> Description;
    /// Readies what the output runs on.
    fn prepare(&self, arguments: &Arguments) -> Result<(), String>;
    /// What is wrong with a build's output.
    fn check(&self, arguments: &Arguments) -> Result<CheckReport, String>;
    /// Runs one entry of a module as the process the runner compares with Rust's.
    fn run_entry(&self, arguments: &Arguments) -> Result<(), String>;
    /// Runs a binary as the process the runner compares with Rust's.
    fn run_binary(&self, arguments: &Arguments) -> Result<(), String>;
    /// What differs between a build and the same build opted in to islands, if anything.
    fn identical(&self, arguments: &Arguments) -> Result<Option<String>, String>;
}

/// Prints `value` as JSON.
fn printed(value: &impl Serialize) -> Result<(), String> {
    let text = serde_json::to_string(value).map_err(|error| error.to_string())?;
    println!("{text}");
    Ok(())
}

/// Answers `<plugin> conformance <command> <arguments>` with `conformance`.
pub fn answer(conformance: &impl Conformance, arguments: &[String]) -> ExitCode {
    let Some((command, rest)) = arguments.split_first() else {
        eprintln!("error: conformance needs a command");
        return ExitCode::from(2);
    };
    let answered = Arguments::parse(rest).and_then(|arguments| match command.as_str() {
        "describe" => printed(&conformance.describe()),
        "prepare" => conformance.prepare(&arguments),
        "check" => printed(&conformance.check(&arguments)?),
        "run-entry" => conformance.run_entry(&arguments),
        "run-binary" => conformance.run_binary(&arguments),
        "identical" => printed(&conformance.identical(&arguments)?),
        other => Err(format!("unknown conformance command `{other}`")),
    });
    match answered {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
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

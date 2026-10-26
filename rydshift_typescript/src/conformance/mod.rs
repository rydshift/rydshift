//! The TypeScript back end's answers to the conformance runner (`rydshift_ir::plugin::conformance`):
//! how its output is laid out, type-checked by TypeScript 7 against no platform's library, and
//! run under Deno. A command is bounded by the runner, which ends the process it runs when it
//! takes too long; a run of an entry or a binary becomes Deno's process, so ending it ends that.

mod check;
mod identity;
mod packages;
mod run;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rydshift_ir::plugin::conformance::{Description, EntryNames, Layout, Strategy};
use serde::Serialize;

/// The fixture driver, which runs one entry of a module and writes the message of a panic that
/// ends it to a file of its own.
const DRIVER: &str = include_str!("../../conformance/driver.ts");
/// The globals generated code names, declared for a check against no platform's library.
const GLOBALS: &str = include_str!("../../conformance/globals.d.ts");

/// Where the runner's output directories are, under the root, and this back end's files there.
const SUPPORT: &str = "target/conformance/typescript";

/// What a conformance command is told, as the runner writes it.
#[derive(Default)]
struct Arguments {
    root: Option<PathBuf>,
    out: Option<PathBuf>,
    modules: Vec<String>,
    binaries: Vec<String>,
    /// Each published package the output imports: its specifier and where it was packaged.
    packages: Vec<(String, PathBuf)>,
    /// The options of the strategy the output was built with.
    options: Vec<String>,
    file: Option<PathBuf>,
    entry: Option<String>,
    panic_file: Option<PathBuf>,
    plain: Option<PathBuf>,
    islands: Option<PathBuf>,
}

impl Arguments {
    fn parse(arguments: &[String]) -> Result<Arguments, String> {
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
                "--module" => parsed.modules.push(value()?),
                "--binary" => parsed.binaries.push(value()?),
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

    fn root(&self) -> Result<&Path, String> {
        self.root
            .as_deref()
            .ok_or_else(|| "--root is required".to_owned())
    }
}

/// What the runner must know of TypeScript output.
fn description() -> Description {
    Description {
        layout: Layout {
            extension: "ts".to_owned(),
            reserved: ["index", "bin", "deps"].map(str::to_owned).to_vec(),
        },
        panic_header: "\nthread 'main' panicked:\n".to_owned(),
        entries: EntryNames::Camel,
        strategies: vec![
            // `isize` and `usize` as bigints, which hold every value of them exactly.
            Strategy {
                package: "fixtures".to_owned(),
                suffix: "bigint".to_owned(),
                settings: "[translation]\nholding = \"bigint\"\n".to_owned(),
                options: Vec::new(),
            },
            // Modules that name one another by the `.js` files they are compiled to, which Deno
            // finds only with sloppy imports, and the runtime by a name of the program's.
            Strategy {
                package: "fixtures".to_owned(),
                suffix: "js-imports".to_owned(),
                settings: "[translation]\nimports = \"js\"\nruntime = \"rydshift-runtime\"\n"
                    .to_owned(),
                options: vec![
                    run::SLOPPY_IMPORTS.to_owned(),
                    format!("{}rydshift-runtime", packages::RUNTIME_AS),
                ],
            },
        ],
        identity: true,
    }
}

/// Prints `value` as JSON.
fn printed(value: &impl Serialize) -> Result<(), String> {
    let text = serde_json::to_string(value).map_err(|error| error.to_string())?;
    println!("{text}");
    Ok(())
}

/// The support files the runner's runs of entries name, written under the root.
fn prepare(root: &Path) -> Result<(), String> {
    let support = root.join(SUPPORT);
    std::fs::create_dir_all(&support)
        .map_err(|error| format!("cannot make {}: {error}", support.display()))?;
    for (name, text) in [("driver.ts", DRIVER), ("globals.d.ts", GLOBALS)] {
        let path = support.join(name);
        std::fs::write(&path, text)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    }
    check::build_runtime(root)
}

/// Answers `<plugin> conformance <command> <arguments>`.
pub fn main(arguments: &[String]) -> ExitCode {
    let Some((command, rest)) = arguments.split_first() else {
        eprintln!("error: conformance needs a command");
        return ExitCode::from(2);
    };
    let answered = Arguments::parse(rest).and_then(|arguments| match command.as_str() {
        "describe" => printed(&description()),
        "prepare" => prepare(arguments.root()?),
        "check" => printed(&check::check(&arguments)?),
        "run-entry" => run::entry(&arguments),
        "run-binary" => run::binary(&arguments),
        "identical" => printed(&identity::difference_of(&arguments)?),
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

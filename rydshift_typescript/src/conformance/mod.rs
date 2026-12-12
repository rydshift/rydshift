//! The TypeScript back end's answers to the conformance runner (`rydshift_ir::plugin::conformance`):
//! how its output is laid out, type-checked by TypeScript 7 against no platform's library, and
//! run under Deno. A command is bounded by the runner, which ends the process it runs when it
//! takes too long; a run of an entry or a binary becomes Deno's process, so ending it ends that.

mod check;
mod identity;
mod packages;
mod run;

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use rydshift_ir::capacity::StringCapacity;
use rydshift_ir::facility::Facility;
use rydshift_ir::plugin::conformance::{
    Arguments, CheckReport, Conformance, Description, EntryNames, Layout, PanicLocations, Strategy,
    StrategyRun, answer,
};

/// The fixture driver, which runs one entry of a module and writes the message of a panic that
/// ends it to a file of its own.
const DRIVER: &str = include_str!("../../conformance/driver.ts");
/// The globals generated code names, declared for a check against no platform's library.
const GLOBALS: &str = include_str!("../../conformance/globals.d.ts");

/// Where the runner's output directories are, under the root, and this back end's files there.
const SUPPORT: &str = "target/conformance/typescript";

/// What the runner must know of TypeScript output.
fn description() -> Description {
    Description {
        layout: Layout {
            extension: "ts".to_owned(),
            reserved: ["index", "bin", "deps"].map(str::to_owned).to_vec(),
        },
        locations: PanicLocations::Reported,
        panic_header: "\nthread 'main' panicked:\n".to_owned(),
        entries: EntryNames::Camel,
        strategies: vec![
            // `isize` and `usize` as bigints, which hold every value of them exactly.
            Strategy {
                packages: vec!["testground".to_owned(), "fixtures".to_owned()],
                suffix: "bigint".to_owned(),
                settings: "[translation]\nholding = \"bigint\"\n".to_owned(),
                options: Vec::new(),
                run: StrategyRun::Run,
                // Strings held as objects too, which carry their capacity.
                string_capacity: StringCapacity::Observed,
            },
            // Modules that name one another by the `.js` files they are compiled to, which Deno
            // finds only with sloppy imports, and the runtime by a name of the program's.
            Strategy {
                packages: vec!["testground".to_owned(), "fixtures".to_owned()],
                suffix: "js-imports".to_owned(),
                settings: "[translation]\nimports = \"js\"\nruntime = \"rydshift-runtime\"\n"
                    .to_owned(),
                options: vec![
                    run::SLOPPY_IMPORTS.to_owned(),
                    format!("{}rydshift-runtime", packages::RUNTIME_AS),
                ],
                run: StrategyRun::Run,
                string_capacity: StringCapacity::Unobserved,
            },
        ],
        identity: true,
        decisions: crate::decisions::declared()
            .into_iter()
            .map(|declared| declared.key)
            .collect(),
        reaches: crate::capabilities::hosts(),
        expresses: crate::capabilities::expressed(),
        // Deno, which runs what the runner runs, locks files; Node refuses each lock as a system
        // without `flock` does.
        facilities: BTreeSet::from([Facility::FileLocks]),
    }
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

/// The TypeScript back end's answers to the conformance runner.
struct TypeScriptConformance;

impl Conformance for TypeScriptConformance {
    fn describe(&self) -> Description {
        description()
    }

    fn prepare(&self, arguments: &Arguments) -> Result<(), String> {
        prepare(arguments.root()?)
    }

    fn check(&self, arguments: &Arguments) -> Result<CheckReport, String> {
        check::check(arguments)
    }

    fn run_entry(&self, arguments: &Arguments) -> Result<(), String> {
        run::entry(arguments)
    }

    fn run_binary(&self, arguments: &Arguments) -> Result<(), String> {
        run::binary(arguments)
    }

    fn identical(&self, arguments: &Arguments) -> Result<Option<String>, String> {
        identity::difference_of(arguments)
    }
}

/// Answers `<plugin> conformance <command> <arguments>`.
pub fn main(arguments: &[String]) -> ExitCode {
    answer(&TypeScriptConformance, arguments)
}

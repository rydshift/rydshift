//! The Swift back end's answers to the conformance runner (`rydshift_ir::plugin::conformance`):
//! how its output is laid out, compiled by `swiftc` against the `RydshiftMirror` runtime, and
//! run. A command is bounded by the runner, which ends the process it runs when it takes too
//! long; a run of an entry or a binary becomes the compiled program's process, so ending it ends
//! that.

mod check;
mod dependencies;
mod islands;
mod platform;
mod run;
mod toolchain;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rydshift_ir::plugin::conformance::{
    Arguments, CheckReport, Conformance, Description, EntryNames, Layout, Strategy, StrategyRun,
    answer,
};

use crate::paths::{EXTENSION, RESERVED};

/// Where this back end keeps what it builds for the runner, under the root.
const SUPPORT: &str = "target/conformance/swift";

/// What the runner must know of Swift output.
fn description() -> Description {
    Description {
        layout: Layout {
            extension: EXTENSION.to_owned(),
            reserved: RESERVED.map(str::to_owned).to_vec(),
        },
        panic_header: "\nthread 'main' panicked:\n".to_owned(),
        entries: EntryNames::Snake,
        strategies: ["ios", "maccatalyst"]
            .into_iter()
            .map(|platform| Strategy {
                package: "fixtures_apple".to_owned(),
                suffix: platform.to_owned(),
                // The package's own settings, for another platform.
                settings: format!(
                    "[translation]\nisolation = \"main-actor\"\nplatform = \"{platform}\"\n"
                ),
                options: vec![format!("{}{platform}", platform::PLATFORM)],
                run: StrategyRun::Check,
            })
            // What is new in a version of the platform, called where the build runs on it.
            .chain([Strategy {
                package: "fixtures_apple".to_owned(),
                suffix: "deployment".to_owned(),
                settings: "[translation]\nisolation = \"main-actor\"\ndeployment = \"26.0\"\n"
                    .to_owned(),
                options: vec![format!("{}26.0", platform::DEPLOYMENT)],
                run: StrategyRun::Run,
            }])
            // Every program an app on the main actor runs is written as one of the main actor.
            .chain([Strategy {
                package: "fixtures".to_owned(),
                suffix: "main-actor".to_owned(),
                settings: "[translation]\nisolation = \"main-actor\"\n".to_owned(),
                options: Vec::new(),
                run: StrategyRun::Run,
            }])
            .collect(),
        identity: false,
        decisions: crate::decisions::declared()
            .into_iter()
            .map(|declared| declared.key)
            .collect(),
        reaches: crate::capabilities::hosts(),
        expresses: crate::capabilities::expressed(),
    }
}

/// Where the programs compiled from the output in `out` are: beside it.
fn build_directory(out: &Path) -> PathBuf {
    out.with_extension("build")
}

/// The Swift back end's answers to the conformance runner.
struct SwiftConformance;

impl Conformance for SwiftConformance {
    fn describe(&self) -> Description {
        description()
    }

    fn prepare(&self, arguments: &Arguments) -> Result<(), String> {
        let root = arguments.root()?;
        toolchain::require_swift()?;
        toolchain::build_runtime(root)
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

    fn identical(&self, _arguments: &Arguments) -> Result<Option<String>, String> {
        Err("the Swift back end does not compare its builds with and without islands".to_owned())
    }
}

/// Answers `<plugin> conformance <command> <arguments>`.
pub fn main(arguments: &[String]) -> ExitCode {
    answer(&SwiftConformance, arguments)
}

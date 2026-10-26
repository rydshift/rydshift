//! The Swift back end's answers to the conformance runner (`rydshift_ir::plugin::conformance`):
//! how its output is laid out, compiled by `swiftc` against the `RydshiftMirror` runtime, and
//! run. A command is bounded by the runner, which ends the process it runs when it takes too
//! long; a run of an entry or a binary becomes the compiled program's process, so ending it ends
//! that.

mod check;
mod run;
mod toolchain;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rydshift_ir::plugin::conformance::{
    Arguments, CheckReport, Conformance, Description, EntryNames, Layout, answer,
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
        strategies: Vec::new(),
        identity: false,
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
        Err("the Swift back end has no build with islands to compare".to_owned())
    }
}

/// Answers `<plugin> conformance <command> <arguments>`.
pub fn main(arguments: &[String]) -> ExitCode {
    answer(&SwiftConformance, arguments)
}

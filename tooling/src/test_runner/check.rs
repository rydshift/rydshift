//! The back end's check of a build's output, which it attributes to the fixture modules and
//! binaries it is in.

use std::collections::BTreeMap;
use std::path::Path;

use rydshift_ir::plugin::conformance::CheckReport;

use super::arguments::RunnerError;
use super::process::{BUILD_TIMEOUT, BackEnd, process_failure, run_command};
use super::published::Variant;

/// What the back end checks of a build: the crate it is of, and the modules, each with its
/// entries, and the binaries it wrote.
pub(super) struct Checked<'checked> {
    pub(super) krate: &'checked str,
    pub(super) modules: &'checked [String],
    /// The private modules the fixture modules share.
    pub(super) shared: &'checked [String],
    pub(super) entries: &'checked BTreeMap<String, Vec<String>>,
    pub(super) binaries: &'checked [String],
}

/// Checks what the build of `variant` wrote under `output`.
pub(super) fn check(
    back_end: &BackEnd,
    root: &Path,
    output: &Path,
    checked: &Checked<'_>,
    variant: &Variant,
    verbose: bool,
) -> Result<CheckReport, RunnerError> {
    let mut command = back_end.conformance("check", root);
    command
        .arg("--out")
        .arg(output)
        .args(["--crate", checked.krate]);
    for module in checked.modules {
        command.args(["--module", module]);
        for entry in checked.entries.get(module).into_iter().flatten() {
            command.arg("--case").arg(format!(
                "{module}::{}",
                back_end.description.entries.name(entry)
            ));
        }
    }
    for module in checked.shared {
        command.args(["--shared", module]);
    }
    for binary in checked.binaries {
        command.args(["--binary", binary]);
    }
    command.args(variant.conformance_arguments());
    // The check compiles the whole output, which grows with the suite, as a build does.
    let ran = run_command(command, root, BUILD_TIMEOUT, verbose)?;
    if !ran.status.success() || ran.timed_out {
        return Ok(CheckReport {
            global: vec![format!(
                "the check of the output failed\n{}",
                process_failure(&ran)
            )],
            ..CheckReport::default()
        });
    }
    serde_json::from_slice(&ran.stdout).map_err(|error| {
        RunnerError::Message(format!(
            "the back end `{}` answered a check with what is not a report: {error}",
            back_end.name
        ))
    })
}

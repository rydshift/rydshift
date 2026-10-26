//! The back end's check of a build's output, which it attributes to the fixture modules and
//! binaries it is in.

use std::path::Path;

use rydshift_ir::plugin::conformance::CheckReport;

use super::arguments::RunnerError;
use super::process::{BackEnd, TOOL_TIMEOUT, process_failure, run_command};
use super::published::Variant;

/// Checks the modules and binaries the build of `variant` wrote under `output`.
pub(super) fn check(
    back_end: &BackEnd,
    root: &Path,
    output: &Path,
    modules: &[String],
    binaries: &[String],
    variant: &Variant,
    verbose: bool,
) -> Result<CheckReport, RunnerError> {
    let mut command = back_end.conformance("check", root);
    command.arg("--out").arg(output);
    for module in modules {
        command.args(["--module", module]);
    }
    for binary in binaries {
        command.args(["--binary", binary]);
    }
    command.args(variant.conformance_arguments());
    let ran = run_command(command, root, TOOL_TIMEOUT, verbose)?;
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

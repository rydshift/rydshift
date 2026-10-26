//! A package with nothing that needs an island generates the same files whether or not the
//! build opted in to islands, but for what the back end says may differ, which it judges
//! (`<plugin> conformance identical`).

use std::path::Path;

use super::arguments::RunnerError;
use super::process::{BUILD_TIMEOUT, TOOL_TIMEOUT, process_failure, remove_directory, run_command};
use super::suite::Tools;
use super::suites::Suite;

/// Builds `suite` again with `--islands` and asks the back end what differs from the build in
/// `plain_directory`, if anything does.
pub(super) fn check_islands_identity(
    suite: &Suite,
    tools: &Tools,
    plain_directory: &Path,
    verbose: bool,
) -> Result<Option<String>, RunnerError> {
    let root = tools.root.as_path();
    let opted_directory = tools
        .back_end
        .output(root, &format!("{}-islands", suite.package));
    remove_directory(&opted_directory)?;
    let mut command = tools.rydshift.command(&tools.back_end, "build");
    command
        .arg("--manifest-path")
        .arg(Path::new(suite.directory).join("Cargo.toml"))
        .arg("--islands")
        .arg("--out")
        .arg(&opted_directory);
    let build = run_command(command, root, BUILD_TIMEOUT, verbose)?;
    if !build.status.success() || build.timed_out {
        return Ok(Some(format!(
            "the build of `{}` with --islands failed\n{}",
            suite.package,
            process_failure(&build)
        )));
    }
    let mut identical = tools.back_end.conformance("identical", root);
    identical
        .arg("--plain")
        .arg(plain_directory)
        .arg("--islands")
        .arg(&opted_directory);
    let judged = run_command(identical, root, TOOL_TIMEOUT, verbose)?;
    if !judged.status.success() || judged.timed_out {
        return Ok(Some(format!(
            "the comparison of `{}` built with --islands failed\n{}",
            suite.package,
            process_failure(&judged)
        )));
    }
    let difference: Option<String> = serde_json::from_slice(&judged.stdout).map_err(|error| {
        RunnerError::Message(format!(
            "the back end `{}` answered a comparison with what is not one: {error}",
            tools.back_end.name
        ))
    })?;
    Ok(difference.map(|problem| format!("`{}` built with --islands: {problem}", suite.package)))
}

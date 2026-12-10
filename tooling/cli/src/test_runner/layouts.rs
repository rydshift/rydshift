//! The layout suite: each crate under `tooling/fixtures/crates/` is built through its manifest, and must
//! write exactly the files its `layout/<back end>.txt` lists, one path per line from the output
//! directory.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use rydshift_ir::plugin::conformance::written;

use super::arguments::{Config, RunnerError};
use super::capabilities::Status;
use super::held::layout_key;
use super::pool::run_in_pool;
use super::process::{
    BUILD_TIMEOUT, BackEnd, Compiler, process_failure, remove_directory, run_command,
};
use super::rejections::list_fixtures;
use super::selection::Checks;

pub(super) struct LayoutReport {
    pub(super) name: String,
    /// What the build wrote that its layout does not list, or the other way about, or why it
    /// failed; `None` when it wrote what the layout lists.
    pub(super) problem: Option<String>,
}

pub(super) fn check_layouts(
    root: &Path,
    rydshift: &Compiler,
    back_end: &BackEnd,
    config: &Config,
    checks: &Checks<'_>,
) -> Result<Vec<LayoutReport>, RunnerError> {
    let mut crates = Vec::new();
    for fixture in list_fixtures(&root.join("tooling/fixtures/crates"))? {
        let Some(name) = fixture
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
        else {
            continue;
        };
        if back_end.held.checked(&layout_key(&name), true)? == Status::Held && checks.covers(&name)
        {
            crates.push(fixture);
        }
    }
    run_in_pool(crates, config.jobs, |fixture| {
        let name = fixture
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let output_directory = back_end.output(root, "layout").join(&name);
        remove_directory(&output_directory)?;
        let layout = fixture
            .join("layout")
            .join(format!("{}.txt", back_end.name));
        let listed = fs::read_to_string(&layout).map_err(|error| {
            RunnerError::io(format!("failed to read {}", layout.display()), error)
        })?;
        let expected: BTreeSet<String> = listed
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect();
        // A target directory outside the fixture, so building one leaves nothing in the tree.
        let mut command = rydshift.command(back_end, "build");
        command
            .arg("--manifest-path")
            .arg(fixture.join("Cargo.toml"))
            .arg("--out")
            .arg(&output_directory)
            .env(
                "CARGO_TARGET_DIR",
                back_end.output(root, "layout-build").join(&name),
            );
        let output = run_command(command, root, BUILD_TIMEOUT, config.verbose)?;
        let problem = if !output.status.success() || output.timed_out {
            Some(format!("the build failed\n{}", process_failure(&output)))
        } else {
            let written: BTreeSet<String> = written(&output_directory)
                .map_err(RunnerError::Message)?
                .into_keys()
                .map(|path| {
                    path.components()
                        .map(|part| part.as_os_str().to_string_lossy().into_owned())
                        .collect::<Vec<_>>()
                        .join("/")
                })
                .collect();
            difference(&expected, &written)
        };
        Ok(LayoutReport { name, problem })
    })?
    .into_iter()
    .collect()
}

/// What the layout lists that the build did not write, and what it wrote that the layout does
/// not list; `None` when they are the same.
fn difference(expected: &BTreeSet<String>, written: &BTreeSet<String>) -> Option<String> {
    let missing: Vec<_> = expected.difference(written).cloned().collect();
    let unexpected: Vec<_> = written.difference(expected).cloned().collect();
    if missing.is_empty() && unexpected.is_empty() {
        return None;
    }
    let mut problem = Vec::new();
    if !missing.is_empty() {
        problem.push(format!("not written: {}", missing.join(", ")));
    }
    if !unexpected.is_empty() {
        problem.push(format!("not listed: {}", unexpected.join(", ")));
    }
    Some(problem.join("; "))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::difference;

    fn set(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|path| (*path).to_owned()).collect()
    }

    #[test]
    fn a_layout_is_the_files_written_exactly() {
        assert_eq!(difference(&set(&["index.ts"]), &set(&["index.ts"])), None);
        assert_eq!(
            difference(&set(&["index.ts", "a.ts"]), &set(&["index.ts", "b.ts"])),
            Some("not written: a.ts; not listed: b.ts".to_owned())
        );
    }
}

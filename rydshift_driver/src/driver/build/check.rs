//! The cargo run that analyses a package: its crates' sessions, and those of its dependencies that
//! are not analysed or whose source changed since.

use std::path::Path;
use std::process::Command as Process;

use crate::driver::messages::{Artifact, run};
use crate::driver::resume::PackageFiles;
use crate::driver::roles::{forget, is_recorded};

/// The crates of an analysis.
pub(super) struct Checked {
    /// The package's own.
    pub crates: Vec<Artifact>,
    /// Those it depends on, with the features it has them built with.
    pub linked: Vec<Artifact>,
    /// Whether any of the package's own was analysed in this run.
    pub renewed: bool,
}

/// Runs `check` on the package at `manifest_path`, whose crates keep what they make in `files`,
/// and gives the crates it compiled for the target, whose outputs are under `target`, or nothing
/// where it failed, which was reported. A crate whose files another unit of it made since, one of
/// other features or dependencies, is analysed again, as cargo would keep the unit it has.
pub(super) fn analyse(
    check: &dyn Fn() -> Process,
    manifest_path: &Path,
    files: &PackageFiles,
    target: &Path,
) -> Result<Option<Checked>, String> {
    let checked = || -> Result<Option<Checked>, String> {
        let ran = run(check())?;
        if !ran.succeeded {
            return Ok(None);
        }
        let (crates, linked): (Vec<Artifact>, Vec<Artifact>) = ran
            .artifacts
            .into_iter()
            .filter(|artifact| artifact.out_dir.starts_with(target))
            .partition(|artifact| artifact.manifest_path == manifest_path);
        let renewed = crates.iter().any(|own| !own.fresh);
        Ok(Some(Checked {
            crates,
            linked,
            renewed,
        }))
    };
    let Some(first) = checked()? else {
        return Ok(None);
    };
    let mut replaced = false;
    for own in &first.crates {
        if !is_recorded(files.directory(), &own.name, &own.out_dir)? {
            forget(&own.out_dir)?;
            replaced = true;
        }
    }
    if replaced { checked() } else { Ok(Some(first)) }
}

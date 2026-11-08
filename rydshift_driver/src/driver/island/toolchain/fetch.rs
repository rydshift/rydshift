//! Sources fetched at the commit they are pinned to, of only the paths a build reads.

use std::path::Path;
use std::process::Command as Process;

use super::ran;

/// A repository at a commit, of which `paths` are checked out, or all of it where it names none.
pub(super) struct Pinned {
    pub repository: &'static str,
    pub commit: &'static str,
    pub paths: &'static [&'static str],
}

/// Fetches `pinned` into `directory`, which is made.
pub(super) fn fetch(pinned: &Pinned, directory: &Path) -> Result<(), String> {
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    let git = |arguments: &[&str]| {
        let mut command = Process::new("git");
        command.args(arguments).current_dir(directory);
        ran(command, &format!("`git {}`", arguments.join(" ")))
    };
    git(&["init", "--quiet"])?;
    git(&["remote", "add", "origin", pinned.repository])?;
    if pinned.paths.is_empty() {
        git(&["fetch", "--quiet", "--depth", "1", "origin", pinned.commit])?;
    } else {
        // Only the paths read are checked out, and only their files are fetched.
        let mut sparse = vec!["sparse-checkout", "set"];
        sparse.extend(pinned.paths);
        git(&sparse)?;
        git(&[
            "fetch",
            "--quiet",
            "--depth",
            "1",
            "--filter=blob:none",
            "origin",
            pinned.commit,
        ])?;
    }
    git(&["checkout", "--quiet", "FETCH_HEAD"])
}

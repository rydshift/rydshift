//! The sessions a build ran, as the runs the wrapper keeps say.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

/// What a build runs a crate's session for.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Session {
    /// The crate analysed as one of the package built.
    Package,
    /// The crate analysed as a dependency.
    Dependency,
    /// The crate compiled into an island as one of the package it is of.
    PackageIsland,
    /// The crate compiled into an island as a dependency.
    DependencyIsland,
    /// The crate compiled for the host, as a procedural macro is.
    Host,
}

/// How many sessions of each kind ran, by crate.
pub type Sessions = BTreeMap<(String, Session), usize>;

/// The parts of a kept run that say what it was.
#[derive(Deserialize)]
struct Run {
    args: Vec<String>,
    env: BTreeMap<String, String>,
}

impl Run {
    fn value_of(&self, flag: &str) -> Option<&str> {
        self.args
            .iter()
            .skip_while(|argument| *argument != flag)
            .nth(1)
            .map(String::as_str)
    }

    fn session(&self) -> Session {
        let is_package = self.env.contains_key("CARGO_PRIMARY_PACKAGE")
            && self.env.get("RYDSHIFT_PACKAGE") == self.env.get("CARGO_PKG_NAME");
        match (
            self.value_of("--target"),
            self.env.contains_key("RYDSHIFT_ISLAND"),
            is_package,
        ) {
            (None, _, _) => Session::Host,
            (Some(_), true, true) => Session::PackageIsland,
            (Some(_), true, false) => Session::DependencyIsland,
            (Some(_), false, true) => Session::Package,
            (Some(_), false, false) => Session::Dependency,
        }
    }
}

/// The sessions kept in `runs`, of `crates` alone: cargo asks what rustc knows of a target with a
/// crate of no source.
pub fn sessions(runs: &Path, crates: &[&str]) -> Result<Sessions, String> {
    let mut sessions = Sessions::new();
    let entries = match std::fs::read_dir(runs) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(sessions),
        Err(error) => return Err(error.to_string()),
    };
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
        let run: Run = serde_json::from_str(&text).map_err(|error| error.to_string())?;
        let Some(name) = run
            .value_of("--crate-name")
            .filter(|name| crates.contains(name))
        else {
            continue;
        };
        let count = sessions
            .entry((name.to_owned(), run.session()))
            .or_default();
        *count = count.saturating_add(1);
    }
    Ok(sessions)
}

/// Removes what a build before kept in `runs`.
pub fn forget_runs(runs: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(runs) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

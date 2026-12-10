//! What a run did natively, kept for every back end and variant of it to compare with: each of
//! them changes the translation alone, so a native entry or binary runs once, and a package that
//! is a workspace of its own is built once.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use super::arguments::RunnerError;
use super::compare::Outcome;

/// What was run natively.
#[derive(PartialEq, Eq, Hash)]
pub(super) enum NativeKey {
    /// An entry of a fixture module, run by the probe.
    Entry {
        package: String,
        module: String,
        entry: String,
    },
    /// A binary, by its native build's path.
    Binary(PathBuf),
}

#[derive(Default)]
pub(super) struct NativeRuns {
    outcomes: Mutex<HashMap<NativeKey, Outcome>>,
    /// Where each package that is a workspace of its own has its binaries built.
    built: Mutex<HashMap<String, PathBuf>>,
}

/// `held`, or why it cannot be had: a thread that held it panicked.
fn held<Value>(held: &Mutex<Value>) -> Result<MutexGuard<'_, Value>, RunnerError> {
    held.lock().map_err(|error| {
        RunnerError::Message(format!(
            "a run panicked holding what the run did natively: {error}"
        ))
    })
}

impl NativeRuns {
    /// What `key` did, run by `run` the first time. Nothing is held while it runs: no two runs
    /// of one key overlap, as each variant's entries are apart and the variants run in turn.
    pub(super) fn outcome(
        &self,
        key: NativeKey,
        run: impl FnOnce() -> Result<Outcome, RunnerError>,
    ) -> Result<Outcome, RunnerError> {
        if let Some(known) = held(&self.outcomes)?.get(&key) {
            return Ok(known.clone());
        }
        let outcome = run()?;
        held(&self.outcomes)?.insert(key, outcome.clone());
        Ok(outcome)
    }

    /// Where `package` has its binaries built, built by `build` the first time.
    pub(super) fn built(
        &self,
        package: &str,
        build: impl FnOnce() -> Result<PathBuf, RunnerError>,
    ) -> Result<PathBuf, RunnerError> {
        if let Some(known) = held(&self.built)?.get(package) {
            return Ok(known.clone());
        }
        let directory = build()?;
        held(&self.built)?.insert(package.to_owned(), directory.clone());
        Ok(directory)
    }
}

//! A run's progress, saved as each part of a suite finishes, so a run stopped partway, by a
//! failure of the machine or by its process ending, resumes with what it did not finish:
//! `--resume` runs the same command again and skips every part an earlier session of it
//! finished. What failed, and the generated code of what passed, are kept part by part too, so
//! nothing a finished part learned is lost with the session.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::arguments::RunnerError;
use super::generated;
use super::process::BackEnd;
use super::record::{Part, Record, record_directory};

/// A part as the progress file names it: its package, and its variant's suffix.
type Named = (String, Option<String>);

#[derive(Serialize, Deserialize)]
struct Saved {
    /// The command line of the run, which `--resume` runs again.
    arguments: Vec<String>,
    /// Each back end's parts the run finished.
    finished: BTreeMap<String, BTreeSet<Named>>,
    /// Whether the run reached its end.
    complete: bool,
}

/// The progress of the run this process makes, and where it is kept.
pub(super) struct Progress {
    saved: Saved,
    path: PathBuf,
}

/// The file the progress of a run is kept in.
fn progress_path(root: &Path) -> PathBuf {
    record_directory(root).join("run.progress.json")
}

impl Progress {
    /// A new run of `arguments`, nothing of it finished.
    pub(super) fn start(root: &Path, arguments: Vec<String>) -> Result<Self, RunnerError> {
        let progress = Self {
            saved: Saved {
                arguments,
                finished: BTreeMap::new(),
                complete: false,
            },
            path: progress_path(root),
        };
        progress.save()?;
        Ok(progress)
    }

    /// The run a stopped session left, to go on with.
    pub(super) fn resumed(root: &Path) -> Result<Self, RunnerError> {
        let path = progress_path(root);
        let text = fs::read_to_string(&path).map_err(|error| {
            RunnerError::io(format!("no run to resume at {}", path.display()), error)
        })?;
        let saved: Saved = serde_json::from_str(&text).map_err(|error| {
            RunnerError::Message(format!(
                "the run at {} is unreadable: {error}",
                path.display()
            ))
        })?;
        if saved.complete {
            return Err(RunnerError::Message(format!(
                "the run at {} reached its end: there is nothing to resume",
                path.display()
            )));
        }
        Ok(Self { saved, path })
    }

    /// The command line the run was started with.
    pub(super) fn arguments(&self) -> &[String] {
        &self.saved.arguments
    }

    /// Whether an earlier session of the run finished `part` of `back_end`.
    pub(super) fn done(&self, back_end: &str, part: &Part) -> bool {
        let done = self
            .saved
            .finished
            .get(back_end)
            .is_some_and(|parts| parts.contains(&named(part)));
        if done {
            let name = match &part.variant {
                Some(variant) => format!("{} ({variant})", part.package),
                None => part.package.clone(),
            };
            println!("{name}: finished in an earlier session of this run");
        }
        done
    }

    /// Keeps what `part` of `back_end` did, as soon as it is done: the record of what failed,
    /// `previous` with what the run `covered` and `failed` so far taken in, the generated code
    /// of what of it passed, and that it is finished.
    pub(super) fn finished(
        &mut self,
        back_end: &BackEnd,
        root: &Path,
        part: &Part,
        previous: Option<&Record>,
        ran: (&Record, &Record, &Record),
    ) -> Result<(), RunnerError> {
        let (covered, failed, passed) = ran;
        let record = previous
            .cloned()
            .unwrap_or_default()
            .merged(covered, failed.clone());
        record.save(&Record::path(root, &back_end.name))?;
        generated::take_in(
            &generated::path(root, &back_end.name),
            &back_end.description.layout,
            &covered.of_part(part),
            &passed.of_part(part),
            |package| back_end.output(root, package),
        )?;
        self.saved
            .finished
            .entry(back_end.name.clone())
            .or_default()
            .insert(named(part));
        self.save()
    }

    /// Marks the run as having reached its end.
    pub(super) fn complete(&mut self) -> Result<(), RunnerError> {
        self.saved.complete = true;
        self.save()
    }

    /// Writes the progress beside itself and renames it into place, so a session stopped
    /// mid-write keeps what was saved before.
    fn save(&self) -> Result<(), RunnerError> {
        if let Some(directory) = self.path.parent() {
            fs::create_dir_all(directory).map_err(|error| {
                RunnerError::io(format!("failed to create {}", directory.display()), error)
            })?;
        }
        let text = serde_json::to_string_pretty(&self.saved).map_err(|error| {
            RunnerError::Message(format!("cannot encode the run's progress: {error}"))
        })?;
        let written = self.path.with_extension("json.partial");
        fs::write(&written, text).map_err(|error| {
            RunnerError::io(format!("failed to write {}", written.display()), error)
        })?;
        fs::rename(&written, &self.path).map_err(|error| {
            RunnerError::io(format!("failed to replace {}", self.path.display()), error)
        })
    }
}

fn named(part: &Part) -> Named {
    (part.package.clone(), part.variant.clone())
}

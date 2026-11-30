//! A run's progress under `.verify/` at the workspace root, written as each step starts and
//! ends, so a run stopped partway, by a failure or by its process ending, resumes where it
//! stopped.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::step::Step;

/// Where a step of a run stands.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Outcome {
    Pending,
    /// Begun, and not ended: its process stopped while it ran.
    Running,
    Passed,
    Failed,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct StepRecord {
    pub(crate) step: Step,
    pub(crate) outcome: Outcome,
}

/// A run: its id, the commit it began on, and each of its steps.
#[derive(Serialize, Deserialize)]
pub(crate) struct RunRecord {
    pub(crate) id: String,
    pub(crate) commit: String,
    pub(crate) steps: Vec<StepRecord>,
}

fn runs_directory(root: &Path) -> PathBuf {
    root.join(".verify")
}

impl RunRecord {
    fn path(root: &Path, id: &str) -> PathBuf {
        runs_directory(root).join(format!("{id}.json"))
    }

    /// A new run of `pipeline` from `root`, every step pending, saved under a fresh id: the
    /// seconds since the epoch, so ids sort by age.
    pub(crate) fn start(root: &Path, pipeline: &[Step], commit: String) -> Result<Self, String> {
        let directory = runs_directory(root);
        fs::create_dir_all(&directory)
            .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| format!("the clock is before the epoch: {error}"))?
            .as_secs();
        let id = format!("{seconds:012}");
        if Self::path(root, &id).exists() {
            return Err(format!(
                "a run `{id}` already exists; start again in a second"
            ));
        }
        let record = Self {
            id,
            commit,
            steps: pipeline
                .iter()
                .map(|&step| StepRecord {
                    step,
                    outcome: Outcome::Pending,
                })
                .collect(),
        };
        record.save(root)?;
        Ok(record)
    }

    /// The run `id`, or the latest when none is named.
    pub(crate) fn load(root: &Path, id: Option<&str>) -> Result<Self, String> {
        let id = match id {
            Some(id) => id.to_owned(),
            None => latest(root)?,
        };
        let path = Self::path(root, &id);
        let text = fs::read_to_string(&path).map_err(|error| {
            format!("cannot read the run `{id}` at {}: {error}", path.display())
        })?;
        serde_json::from_str(&text).map_err(|error| {
            format!(
                "the run `{id}` at {} is unreadable: {error}",
                path.display()
            )
        })
    }

    /// The positions of the steps a run takes, in order: each that has not passed, the steps that
    /// ready the tree when anything is left to check in it, and each that checks the output of
    /// a step taken before it.
    pub(crate) fn to_take(&self) -> Vec<usize> {
        let unchecked = self
            .steps
            .iter()
            .any(|step| !step.step.readies() && step.outcome != Outcome::Passed);
        let mut taken: Vec<Step> = Vec::new();
        let mut positions = Vec::new();
        for (position, step) in self.steps.iter().enumerate() {
            let checks_taken = step
                .step
                .checks_output_of()
                .iter()
                .any(|checked| taken.contains(checked));
            if step.outcome != Outcome::Passed || (unchecked && step.step.readies()) || checks_taken
            {
                taken.push(step.step);
                positions.push(position);
            }
        }
        positions
    }

    /// Sets the outcome of the step at `position` and saves the run.
    pub(crate) fn set(
        &mut self,
        root: &Path,
        position: usize,
        outcome: Outcome,
    ) -> Result<(), String> {
        if let Some(step) = self.steps.get_mut(position) {
            step.outcome = outcome;
        }
        self.save(root)
    }

    /// Writes the record beside itself and renames it into place, so a run stopped mid-write
    /// keeps its previous state.
    fn save(&self, root: &Path) -> Result<(), String> {
        let path = Self::path(root, &self.id);
        let staged = path.with_extension("json.partial");
        let text = serde_json::to_string_pretty(self)
            .map_err(|error| format!("cannot encode the run `{}`: {error}", self.id))?;
        fs::write(&staged, text)
            .and_then(|()| fs::rename(&staged, &path))
            .map_err(|error| format!("cannot save the run at {}: {error}", path.display()))
    }
}

/// The id of the newest run.
fn latest(root: &Path) -> Result<String, String> {
    let directory = runs_directory(root);
    let entries = fs::read_dir(&directory)
        .map_err(|error| format!("no runs to resume in {}: {error}", directory.display()))?;
    let mut newest: Option<String> = None;
    for entry in entries {
        let path = entry
            .map_err(|error| format!("cannot list the runs in {}: {error}", directory.display()))?
            .path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        if let Some(id) = path.file_stem().and_then(|stem| stem.to_str())
            && newest.as_deref().is_none_or(|known| id > known)
        {
            newest = Some(id.to_owned());
        }
    }
    newest.ok_or_else(|| format!("no runs to resume in {}", directory.display()))
}

#[cfg(test)]
mod tests {
    use super::{Outcome, RunRecord, Step, StepRecord};

    fn run(steps: &[(Step, Outcome)]) -> RunRecord {
        RunRecord {
            id: String::from("0"),
            commit: String::from("0"),
            steps: steps
                .iter()
                .map(|&(step, outcome)| StepRecord { step, outcome })
                .collect(),
        }
    }

    #[test]
    fn a_rerun_suite_takes_the_snapshots_of_its_code_again() {
        let record = run(&[
            (Step::Fmt, Outcome::Passed),
            (Step::Build, Outcome::Passed),
            (Step::Typescript, Outcome::Failed),
            (Step::Snapshots, Outcome::Passed),
            (Step::Clippy, Outcome::Passed),
        ]);
        assert_eq!(record.to_take(), vec![0, 1, 2, 3]);
    }

    #[test]
    fn a_run_with_nothing_left_takes_nothing() {
        let record = run(&[
            (Step::Fmt, Outcome::Passed),
            (Step::Build, Outcome::Passed),
            (Step::Swift, Outcome::Passed),
            (Step::Snapshots, Outcome::Passed),
        ]);
        assert_eq!(record.to_take(), Vec::<usize>::new());
    }

    #[test]
    fn a_failed_check_alone_readies_the_tree_and_takes_no_suite() {
        let record = run(&[
            (Step::Fmt, Outcome::Passed),
            (Step::Build, Outcome::Passed),
            (Step::Typescript, Outcome::Passed),
            (Step::Snapshots, Outcome::Passed),
            (Step::Clippy, Outcome::Running),
        ]);
        assert_eq!(record.to_take(), vec![0, 1, 4]);
    }
}

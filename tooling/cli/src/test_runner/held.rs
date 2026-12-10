//! What a back end is held to, as the tables of `docs/capabilities/` say, checked against the
//! tree and against what the back end's plugin says of itself before anything runs.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::path::Path;

use rydshift_ir::plugin::conformance::Description;

use super::arguments::RunnerError;
use super::capabilities::{Capabilities, Column, DIRECTORY, Status, inventory};
use super::projects::PROJECTS;
use super::published::has_published;
use super::suites::SUITES;

pub(super) struct Held {
    name: String,
    column: Column,
    capabilities: Capabilities,
}

pub(super) fn module_key(package: &str, module: &str) -> String {
    format!("{package}::{module}")
}

pub(super) fn binary_key(package: &str, binary: &str) -> String {
    format!("{package}::bin::{binary}")
}

pub(super) fn published_key(package: &str) -> String {
    format!("{package}::published")
}

pub(super) fn rejection_key(fixture: &str) -> String {
    format!("fail::{fixture}")
}

pub(super) fn layout_key(krate: &str) -> String {
    format!("crates::{krate}")
}

pub(super) fn project_key(project: &str) -> String {
    format!("project::{project}")
}

/// The names of `values` as the tables write them.
fn names<Value: Debug>(values: impl IntoIterator<Item = Value>) -> BTreeSet<String> {
    values
        .into_iter()
        .map(|value| format!("{value:?}"))
        .collect()
}

impl Held {
    /// What the back end `name`, which describes itself as `description`, is held to.
    pub(super) fn of(
        root: &Path,
        name: &str,
        description: &Description,
    ) -> Result<Held, RunnerError> {
        let column = Column::of_back_end(name).ok_or_else(|| {
            RunnerError::Message(format!(
                "the back end `{name}` has no column in {DIRECTORY}"
            ))
        })?;
        let capabilities = Capabilities::read(root).map_err(RunnerError::Message)?;
        let fixtures = inventory(root).map_err(RunnerError::Message)?;
        let others: BTreeSet<String> = SUITES
            .iter()
            .filter(|suite| has_published(suite))
            .map(|suite| published_key(suite.package))
            .chain(PROJECTS.iter().map(|project| project_key(project.name)))
            .collect();
        let mut problems = capabilities.problems(&fixtures, Some(&others));
        let described = [
            ("Platforms", names(&description.reaches)),
            ("Needs expressed", names(&description.expresses)),
            ("Facilities", names(&description.facilities)),
            ("Decisions", description.decisions.iter().cloned().collect()),
        ];
        for (row, described) in described {
            let written = capabilities
                .declared
                .get(row)
                .map(|columns| column.pick(columns));
            if written != Some(&described) {
                problems.push(format!(
                    "{DIRECTORY}/README.md says of `{name}` that its {row} are {written:?}, and its plugin says {described:?}"
                ));
            }
        }
        if !problems.is_empty() {
            return Err(RunnerError::Message(problems.join("\n")));
        }
        Ok(Held {
            name: name.to_owned(),
            column,
            capabilities,
        })
    }

    /// What the back end is held to of `key`.
    pub(super) fn status(&self, key: &str) -> Result<Status, RunnerError> {
        self.capabilities
            .row(key)
            .map(|row| row.status(self.column))
            .ok_or_else(|| {
                RunnerError::Message(format!(
                    "`{key}` has no row in {DIRECTORY}: add one that says what each back end is held to"
                ))
            })
    }

    /// The status of `key`, refused when it says the back end builds what it does not, or the
    /// other way about.
    pub(super) fn checked(&self, key: &str, builds: bool) -> Result<Status, RunnerError> {
        let status = self.status(key)?;
        let file = self.file(key);
        let back_end = &self.name;
        match (status, builds) {
            (Status::Inapplicable, true) => Err(RunnerError::Message(format!(
                "{file} says `{key}` is n/a for {back_end}, which builds it: say whether it is held"
            ))),
            (Status::Held | Status::NotHeld, false) => Err(RunnerError::Message(format!(
                "{file} says `{key}` is {} for {back_end}, which does not build it: say n/a",
                status.text()
            ))),
            (Status::Held | Status::NotHeld, true) | (Status::Inapplicable, false) => Ok(status),
        }
    }

    /// Why the back end does not run `key`.
    pub(super) fn unheld(&self, key: &str) -> String {
        format!("`{key}` is not held by {} in {}", self.name, self.file(key))
    }

    fn file(&self, key: &str) -> String {
        match self.capabilities.row(key) {
            Some(row) => format!("{DIRECTORY}/{}", row.file),
            None => DIRECTORY.to_owned(),
        }
    }
}

//! The tables of `docs/capabilities/` have a row of every fixture and of nothing else, and the
//! README's summary is what the rows add up to. The runner refuses to run on either, and on a
//! row that disagrees with what a back end builds, which only it can tell.

#[path = "../src/capabilities.rs"]
mod capabilities;
#[path = "../src/fixture_modules.rs"]
mod fixture_modules;
#[path = "../src/suites.rs"]
mod suites;

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::path::{Path, PathBuf};

use capabilities::{Capabilities, Column, Status, inventory};
use suites::SUITES;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read() -> Result<Capabilities, String> {
    Capabilities::read(&root())
}

#[test]
fn every_fixture_has_one_row_every_row_a_fixture_and_the_summary_adds_up() -> Result<(), String> {
    let problems = read()?.problems(&inventory(&root())?, None);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

#[test]
fn each_back_end_has_its_column_and_declares_each_row() -> Result<(), String> {
    let capabilities = read()?;
    for column in Column::ALL {
        assert_eq!(Column::of_back_end(column.back_end()), Some(column));
    }
    for row in ["Platforms", "Needs expressed", "Facilities", "Decisions"] {
        assert!(
            capabilities.declared.contains_key(row),
            "docs/capabilities/README.md does not say what each back end declares of {row}"
        );
    }
    Ok(())
}

/// The names of `values` as the tables write them.
fn names<Value: Debug>(values: impl IntoIterator<Item = Value>) -> BTreeSet<String> {
    values
        .into_iter()
        .map(|value| format!("{value:?}"))
        .collect()
}

/// A row of a suite says `n/a` for exactly the back ends that do not build the suite, as the
/// README's table of what each declares tells: those that do not reach its platform, or lack a
/// decision, need or facility it is built with.
#[test]
fn a_suite_is_n_a_where_its_back_end_does_not_build_it() -> Result<(), String> {
    let capabilities = read()?;
    let declared = |row: &str, column: Column| -> BTreeSet<String> {
        capabilities
            .declared
            .get(row)
            .map(|columns| column.pick(columns).clone())
            .unwrap_or_default()
    };
    let mut wrong = Vec::new();
    for suite in SUITES {
        let prefix = format!("{}::", suite.package);
        for column in Column::ALL {
            let builds = names(suite.platform).is_subset(&declared("Platforms", column))
                && suite
                    .decides
                    .iter()
                    .all(|key| declared("Decisions", column).contains(*key))
                && names(suite.needs).is_subset(&declared("Needs expressed", column))
                && names(suite.facilities).is_subset(&declared("Facilities", column));
            for key in capabilities
                .areas
                .iter()
                .flat_map(|area| &area.keys)
                .filter(|key| key.starts_with(&prefix))
            {
                let status = capabilities.row(key).map(|row| row.status(column));
                if (status == Some(Status::Inapplicable)) == builds {
                    wrong.push(format!(
                        "`{key}` is {} for {}, which {} its suite",
                        status.map_or("missing", Status::text),
                        column.back_end(),
                        if builds { "builds" } else { "does not build" }
                    ));
                }
            }
        }
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("\n"))
    }
}

#[test]
fn the_stubs_are_held_to_nothing() -> Result<(), String> {
    let capabilities = read()?;
    let held: Vec<String> = capabilities
        .areas
        .iter()
        .flat_map(|area| &area.keys)
        .filter_map(|key| Some((key, capabilities.row(key)?)))
        .filter(|(_, row)| {
            row.status(Column::Kotlin) == Status::Held || row.status(Column::CSharp) == Status::Held
        })
        .map(|(key, row)| format!("`{key}` in {}", row.file))
        .collect();
    if held.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the Kotlin and C# stubs refuse every crate, and are held to {}",
            held.join(", ")
        ))
    }
}

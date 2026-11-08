//! Suites built a second time with a translation decision set away from its default, whose
//! every entry and binary must still behave as the Rust does. Which, and with what, is the
//! back end's to say (`Description::strategies`).

use std::fs;
use std::path::Path;

use rydshift_ir::plugin::conformance::Strategy;

use super::arguments::RunnerError;
use super::process::BackEnd;
use super::published::Variant;
use super::suites::Suite;

/// The decisions `suite` is built with a second time each.
pub(super) fn strategies_of<'back_end>(
    back_end: &'back_end BackEnd,
    suite: &'back_end Suite,
) -> impl Iterator<Item = &'back_end Strategy> {
    back_end
        .description
        .strategies
        .iter()
        .filter(move |strategy| {
            strategy
                .packages
                .iter()
                .any(|package| package == suite.package)
        })
}

/// The variant that builds a suite with `strategy`: its settings in a file of their own.
pub(super) fn variant(
    strategy: &Strategy,
    back_end: &BackEnd,
    root: &Path,
) -> Result<Variant, RunnerError> {
    let directory = back_end.output(root, "strategies").join(&strategy.suffix);
    fs::create_dir_all(&directory).map_err(|error| {
        RunnerError::io(format!("failed to create {}", directory.display()), error)
    })?;
    let config = directory.join("rydshift.toml");
    fs::write(&config, &strategy.settings)
        .map_err(|error| RunnerError::io(format!("failed to write {}", config.display()), error))?;
    Ok(Variant {
        suffix: Some(strategy.suffix.clone()),
        registry: None,
        config: Some(config),
        packages: Vec::new(),
        options: strategy.options.clone(),
        run: strategy.run,
        string_capacity: strategy.string_capacity,
    })
}

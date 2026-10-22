//! Suites built a second time with a translation decision set away from its default, whose
//! every entry and binary must still behave as the Rust does.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::arguments::RunnerError;
use super::published::Variant;
use super::suites::Suite;

/// A decision a suite is built with a second time, as `rydshift.toml` writes it.
pub(super) struct Strategy {
    package: &'static str,
    /// What the suite's output and reports are named for.
    pub(super) suffix: &'static str,
    settings: &'static str,
}

const STRATEGIES: &[Strategy] = &[
    // `isize` and `usize` as bigints, which hold every value of them exactly.
    Strategy {
        package: "fixtures",
        suffix: "bigint",
        settings: "[translation]\nintegers = \"bigint\"\n",
    },
];

/// The decisions `suite` is built with a second time each.
pub(super) fn strategies_of(suite: &Suite) -> impl Iterator<Item = &'static Strategy> {
    STRATEGIES
        .iter()
        .filter(move |strategy| strategy.package == suite.package)
}

/// The variant that builds a suite with `strategy`: its settings in a file of their own.
pub(super) fn variant(strategy: &Strategy, root: &Path) -> Result<Variant, RunnerError> {
    let directory = root
        .join("target/rydshift-strategies")
        .join(strategy.suffix);
    fs::create_dir_all(&directory).map_err(|error| {
        RunnerError::io(format!("failed to create {}", directory.display()), error)
    })?;
    let config = directory.join("rydshift.toml");
    fs::write(&config, strategy.settings)
        .map_err(|error| RunnerError::io(format!("failed to write {}", config.display()), error))?;
    Ok(Variant {
        suffix: Some(strategy.suffix),
        registry: None,
        resolutions: BTreeMap::new(),
        import_map: None,
        config: Some(config),
    })
}

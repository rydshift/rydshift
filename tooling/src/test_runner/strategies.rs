//! Suites built a second time with a translation decision set away from its default, whose
//! every entry and binary must still behave as the Rust does.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::arguments::RunnerError;
use super::published::{ExportNames, Variant};
use super::suites::Suite;

/// A decision a suite is built with a second time, as `rydshift.toml` writes it.
pub(super) struct Strategy {
    package: &'static str,
    /// What the suite's output and reports are named for.
    pub(super) suffix: &'static str,
    settings: &'static str,
    /// Whether its modules name one another by other than their files.
    sloppy_imports: bool,
    /// What its generated code imports the runtime by, in place of `@rydshift/mirror`, which
    /// the type-check and Deno resolve to the runtime's build.
    runtime: Option<&'static str>,
    /// How its generated code names what Rust names.
    names: ExportNames,
}

const STRATEGIES: &[Strategy] = &[
    // `isize` and `usize` as bigints, which hold every value of them exactly.
    Strategy {
        package: "fixtures",
        suffix: "bigint",
        settings: "[translation]\nintegers = \"bigint\"\n",
        sloppy_imports: false,
        runtime: None,
        names: ExportNames::Camel,
    },
    // Modules that name one another by the `.js` files they are compiled to, and the runtime
    // by a name of the program's.
    Strategy {
        package: "fixtures",
        suffix: "js-imports",
        settings: "[translation]\nimports = \"js\"\nruntime = \"rydshift-runtime\"\n",
        sloppy_imports: true,
        runtime: Some("rydshift-runtime"),
        names: ExportNames::Camel,
    },
    // Every name as Rust writes it.
    Strategy {
        package: "fixtures",
        suffix: "preserve",
        settings: "[translation]\nnaming = \"preserve\"\n",
        sloppy_imports: false,
        runtime: None,
        names: ExportNames::Rust,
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
    // The type-check reads the runtime's declarations, and Deno runs its build.
    let resolutions: BTreeMap<String, PathBuf> = strategy
        .runtime
        .map(|name| {
            (
                name.to_owned(),
                root.join("mirror/typescript/dist/index.d.ts"),
            )
        })
        .into_iter()
        .collect();
    let import_map = match strategy.runtime {
        None => None,
        Some(name) => {
            let built = root.join("mirror/typescript/dist/index.js");
            let map = serde_json::json!({ "imports": { name: built.display().to_string() } });
            let path = directory.join("import-map.json");
            fs::write(&path, map.to_string()).map_err(|error| {
                RunnerError::io(format!("failed to write {}", path.display()), error)
            })?;
            Some(path)
        }
    };
    Ok(Variant {
        suffix: Some(strategy.suffix),
        registry: None,
        resolutions,
        import_map,
        config: Some(config),
        sloppy_imports: strategy.sloppy_imports,
        names: strategy.names,
    })
}

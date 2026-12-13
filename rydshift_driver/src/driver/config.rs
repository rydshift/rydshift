//! `rydshift.toml`, the settings of a build: beside the package manifest, at the workspace
//! root, or where `RYDSHIFT_CONFIG` says.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use rydshift_ir::island::path::{Forced, ItemPath};
use rydshift_ir::translation::{Declared, ModuleSettings, Settings, Translation};
use serde::Deserialize;

/// Overrides where `rydshift build` looks for its settings.
const CONFIG_ENV: &str = "RYDSHIFT_CONFIG";
const CONFIG_FILE: &str = "rydshift.toml";

/// `rydshift.toml` as it is written. An unknown key is an error: a misspelled setting must
/// not pass silently.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Written {
    /// The back end the build generates with.
    backend: Option<String>,
    #[serde(default)]
    islands: bool,
    /// The package's features the build enables, as cargo's `--features` does.
    #[serde(default)]
    features: Vec<String>,
    #[serde(default)]
    island: IslandTable,
    /// `[translation]`, read into typed settings by `translation`: what it holds is keyed by
    /// the decisions, which `toml` cannot check by itself.
    #[serde(default)]
    translation: toml::Table,
}

/// The key of `[translation]` whose tables are each a module's.
const MODULES_KEY: &str = "modules";

/// The decisions a table sets, each a key with a strategy, against the driver's decisions and
/// those the back end declares.
fn settings(table: &toml::Table, at: &str, declared: &[Declared]) -> Result<Settings, String> {
    let mut settings = Settings::default();
    for (key, value) in table {
        let Some(strategy) = value.as_str() else {
            return Err(format!("`{at}.{key}` is a strategy, written as a string"));
        };
        settings
            .set(key, strategy, declared)
            .map_err(|error| format!("`{at}`: {error}"))?;
    }
    Ok(settings)
}

/// `[translation]` and the tables of `[translation.modules]`, for a back end that declares
/// `declared`.
fn translation(table: &toml::Table, declared: Vec<Declared>) -> Result<Translation, String> {
    let mut build = table.clone();
    let modules = match build.remove(MODULES_KEY) {
        None => Vec::new(),
        Some(toml::Value::Table(modules)) => modules
            .iter()
            .map(|(path, value)| {
                let at = format!("translation.modules.\"{path}\"");
                let toml::Value::Table(table) = value else {
                    return Err(format!("`{at}` is a table of decisions"));
                };
                Ok(ModuleSettings {
                    module: ItemPath::parse(path).map_err(|error| format!("`{at}`: {error}"))?,
                    settings: settings(table, &at, &declared)?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?,
        Some(_) => return Err("`translation.modules` is a table of modules".to_owned()),
    };
    Ok(Translation {
        build: settings(&build, "translation", &declared)?,
        modules,
        declared,
    })
}

/// `[island]`: items set aside for the island by path, whatever they need, and how many crates
/// its build compiles at once.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct IslandTable {
    #[serde(default)]
    functions: Vec<String>,
    #[serde(default)]
    modules: Vec<String>,
    jobs: Option<NonZeroUsize>,
}

/// The paths in `written`, each read into its parts.
fn paths(written: &[String]) -> Result<Vec<ItemPath>, String> {
    written
        .iter()
        .map(|text| {
            ItemPath::parse(text).map_err(|error| format!("`[island]` path `{text}`: {error}"))
        })
        .collect()
}

/// The settings of a build. What `[translation]` decides is read once the back end is known,
/// whose capabilities follow from the opt-in.
#[derive(Default, Debug, PartialEq)]
pub(super) struct Config {
    pub back_end: Option<String>,
    pub islands: bool,
    pub features: Vec<String>,
    pub forced: Forced,
    /// How many crates the island's build compiles at once, which an optimized compilation of a
    /// large crate may need fewer of than the analysis.
    pub island_jobs: Option<NonZeroUsize>,
    translation: toml::Table,
    /// The file the settings were read from, for a message.
    from: Option<PathBuf>,
}

impl Config {
    fn parse(text: &str) -> Result<Config, String> {
        let written: Written = toml::from_str(text).map_err(|error| error.to_string())?;
        Ok(Config {
            back_end: written.backend,
            islands: written.islands,
            features: written.features,
            forced: Forced {
                functions: paths(&written.island.functions)?,
                modules: paths(&written.island.modules)?,
            },
            island_jobs: written.island.jobs,
            translation: written.translation,
            from: None,
        })
    }

    /// What `[translation]` decides, for a back end that declares `declared`.
    pub(super) fn translation(&self, declared: Vec<Declared>) -> Result<Translation, String> {
        translation(&self.translation, declared).map_err(|error| match &self.from {
            Some(path) => format!("invalid {}: {error}", path.display()),
            None => error,
        })
    }

    /// Whether the settings are those beside a manifest in `directory`.
    pub(super) fn is_beside(&self, directory: &Path) -> bool {
        self.from.as_deref().and_then(Path::parent) == Some(directory)
    }

    fn read(path: &Path, text: &str) -> Result<Config, String> {
        let config =
            Config::parse(text).map_err(|error| format!("invalid {}: {error}", path.display()))?;
        Ok(Config {
            from: Some(path.to_path_buf()),
            ..config
        })
    }

    /// The settings from `RYDSHIFT_CONFIG` when set, otherwise from the first `rydshift.toml`
    /// found in `directories`; the defaults when there is none.
    pub(super) fn load(directories: &[&Path]) -> Result<Config, String> {
        if let Some(path) = std::env::var_os(CONFIG_ENV).map(PathBuf::from) {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            return Config::read(&path, &text);
        }
        for directory in directories {
            let path = directory.join(CONFIG_FILE);
            match std::fs::read_to_string(&path) {
                Ok(text) => return Config::read(&path, &text),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
            }
        }
        Ok(Config::default())
    }
}

#[cfg(test)]
mod tests {
    use rydshift_ir::decisions::Chosen;
    use rydshift_ir::island::path::{Forced, ItemPath};
    use rydshift_ir::translation::{Declared, INTEGERS, Integers, Scope};

    use std::num::NonZeroUsize;

    use super::Config;

    #[test]
    fn config_defaults_to_no_islands() {
        assert_eq!(Config::parse(""), Ok(Config::default()));
    }

    #[test]
    fn config_opts_in_to_islands_and_names_its_back_end() {
        assert_eq!(
            Config::parse("backend = \"typescript\"\nislands = true\n"),
            Ok(Config {
                back_end: Some("typescript".to_owned()),
                islands: true,
                ..Config::default()
            })
        );
    }

    #[test]
    fn config_names_the_features_the_build_enables() {
        assert_eq!(
            Config::parse("features = [\"appkit\", \"swiftui\"]\n"),
            Ok(Config {
                features: vec!["appkit".to_owned(), "swiftui".to_owned()],
                ..Config::default()
            })
        );
    }

    #[test]
    fn config_rejects_unknown_keys() {
        let error = Config::parse("islnads = true\n");
        assert!(
            error
                .as_ref()
                .is_err_and(|message| message.contains("islnads")),
            "{error:?}"
        );
    }

    #[test]
    fn config_rejects_a_wrong_type() {
        assert!(Config::parse("islands = \"yes\"\n").is_err());
    }

    #[test]
    fn config_sets_items_aside_by_path() {
        let parsed = Config::parse(
            "islands = true\n[island]\nfunctions = [\"codec::tables::decode\"]\nmodules = [\"codec::simd\"]\n",
        );
        let path = |segments: &[&str]| ItemPath {
            crate_name: "codec".to_owned(),
            segments: segments
                .iter()
                .map(|segment| (*segment).to_owned())
                .collect(),
        };
        assert_eq!(
            parsed.map(|config| config.forced),
            Ok(Forced {
                functions: vec![path(&["tables", "decode"])],
                modules: vec![path(&["simd"])],
            })
        );
    }

    #[test]
    fn config_reads_the_island_builds_jobs_and_refuses_none() {
        assert_eq!(
            Config::parse("[island]\njobs = 1\n").map(|config| config.island_jobs),
            Ok(NonZeroUsize::new(1))
        );
        assert_eq!(Config::parse("").map(|config| config.island_jobs), Ok(None));
        assert!(Config::parse("[island]\njobs = 0\n").is_err());
        assert!(Config::parse("[island]\njobs = \"one\"\n").is_err());
    }

    #[test]
    fn config_refuses_what_is_no_path_and_keys_it_does_not_know() {
        assert_eq!(
            Config::parse("[island]\nfunctions = [\"codec::Table<u8>::get\"]\n"),
            Err("`[island]` path `codec::Table<u8>::get`: `Table<u8>` is not a name".to_owned())
        );
        assert!(
            Config::parse("[island]\nfunction = [\"codec::decode\"]\n")
                .is_err_and(|message| message.contains("function"))
        );
    }

    #[test]
    fn config_reads_the_translation_of_the_build_and_of_a_module() {
        let parsed = Config::parse(
            "[translation]\nintegers = \"wrapping\"\n[translation.modules.\"codec::money\"]\nintegers = \"checked\"\n",
        );
        let translation = parsed.and_then(|config| config.translation(Vec::new()));
        assert_eq!(
            translation
                .as_ref()
                .map(|translation| translation.build.strategy(INTEGERS)),
            Ok(Some(Integers::Wrapping))
        );
        assert_eq!(
            translation.map(|translation| translation
                .modules
                .into_iter()
                .map(|scoped| (
                    scoped.module.to_string(),
                    scoped.settings.strategy(INTEGERS)
                ))
                .collect::<Vec<_>>()),
            Ok(vec![("codec::money".to_owned(), Some(Integers::Checked))])
        );
    }

    #[test]
    fn config_reads_what_the_back_end_declares() {
        let declared = vec![Declared::text(
            "runtime",
            "a module specifier",
            Scope::Narrowable,
        )];
        let parsed = Config::parse("[translation]\nruntime = \"@scope/runtime\"\n");
        assert_eq!(
            parsed
                .and_then(|config| config.translation(declared))
                .map(|translation| translation.build.narrowed_chosen(&translation.declared)),
            Ok(Chosen::new([(
                "runtime".to_owned(),
                "@scope/runtime".to_owned()
            )]))
        );
    }

    #[test]
    fn config_refuses_a_decision_or_strategy_it_does_not_know_and_says_where() {
        let read =
            |text: &str| Config::parse(text).and_then(|config| config.translation(Vec::new()));
        assert_eq!(
            read("[translation]\nintegers = \"saturating\"\n"),
            Err("`translation`: `saturating` is no strategy of `integers`: its strategies are `wrapping`, `checked` and `unchecked`".to_owned())
        );
        assert_eq!(
            read("[translation.modules.\"codec::money\"]\nnumbers = \"wrapping\"\n"),
            Err("`translation.modules.\"codec::money\"`: `numbers` is no translation decision: the decisions are `integers`, `bounds` and `panics`".to_owned())
        );
        assert_eq!(
            read("[translation]\nintegers = true\n"),
            Err("`translation.integers` is a strategy, written as a string".to_owned())
        );
    }
}

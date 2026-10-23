//! `rydshift.toml`, the settings of a build: beside the package manifest, at the workspace
//! root, or where `RYDSHIFT_CONFIG` says.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::island::path::{Forced, ItemPath};
use crate::translation::{ModuleSettings, Settings, Translation};

/// Overrides where `rydshift build` looks for its settings.
const CONFIG_ENV: &str = "RYDSHIFT_CONFIG";
const CONFIG_FILE: &str = "rydshift.toml";

/// `rydshift.toml` as it is written. An unknown key is an error: a misspelled setting must
/// not pass silently.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Written {
    #[serde(default)]
    wasm: bool,
    #[serde(default)]
    island: IslandTable,
    /// `[translation]`, read into typed settings by `translation`: what it holds is keyed by
    /// the decisions, which `toml` cannot check by itself.
    #[serde(default)]
    translation: toml::Table,
}

/// The key of `[translation]` whose tables are each a module's.
const MODULES_KEY: &str = "modules";

/// The decisions a table sets, each a key with a strategy.
fn settings(table: &toml::Table, at: &str) -> Result<Settings, String> {
    let mut settings = Settings::default();
    for (key, value) in table {
        let Some(strategy) = value.as_str() else {
            return Err(format!("`{at}.{key}` is a strategy, written as a string"));
        };
        settings
            .set(key, strategy)
            .map_err(|error| format!("`{at}`: {error}"))?;
    }
    Ok(settings)
}

/// `[translation]` and the tables of `[translation.modules]`.
fn translation(table: &toml::Table) -> Result<Translation, String> {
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
                    settings: settings(table, &at)?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?,
        Some(_) => return Err("`translation.modules` is a table of modules".to_owned()),
    };
    Ok(Translation {
        build: settings(&build, "translation")?,
        modules,
    })
}

/// `[island]`: items set aside for the island by path, whatever they need.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct IslandTable {
    #[serde(default)]
    functions: Vec<String>,
    #[serde(default)]
    modules: Vec<String>,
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

/// The settings of a build.
#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Config {
    pub wasm: bool,
    pub forced: Forced,
    pub translation: Translation,
}

impl Config {
    fn parse(text: &str) -> Result<Config, String> {
        let written: Written = toml::from_str(text).map_err(|error| error.to_string())?;
        Ok(Config {
            wasm: written.wasm,
            forced: Forced {
                functions: paths(&written.island.functions)?,
                modules: paths(&written.island.modules)?,
            },
            translation: translation(&written.translation)?,
        })
    }

    /// The settings from `RYDSHIFT_CONFIG` when set, otherwise from the first `rydshift.toml`
    /// found in `directories`; the defaults when there is none.
    pub(super) fn load(directories: &[&Path]) -> Result<Config, String> {
        if let Some(path) = std::env::var_os(CONFIG_ENV).map(PathBuf::from) {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            return Config::parse(&text)
                .map_err(|error| format!("invalid {}: {error}", path.display()));
        }
        for directory in directories {
            let path = directory.join(CONFIG_FILE);
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    return Config::parse(&text)
                        .map_err(|error| format!("invalid {}: {error}", path.display()));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
            }
        }
        Ok(Config::default())
    }
}

#[cfg(test)]
mod tests {
    use super::Config;
    use crate::island::path::{Forced, ItemPath};
    use crate::translation::Integers;

    #[test]
    fn config_defaults_to_no_wasm() {
        assert_eq!(Config::parse(""), Ok(Config::default()));
    }

    #[test]
    fn config_opts_in_to_wasm() {
        assert_eq!(
            Config::parse("wasm = true\n"),
            Ok(Config {
                wasm: true,
                ..Config::default()
            })
        );
    }

    #[test]
    fn config_rejects_unknown_keys() {
        let error = Config::parse("wsam = true\n");
        assert!(
            error
                .as_ref()
                .is_err_and(|message| message.contains("wsam")),
            "{error:?}"
        );
    }

    #[test]
    fn config_rejects_a_wrong_type() {
        assert!(Config::parse("wasm = \"yes\"\n").is_err());
    }

    #[test]
    fn config_sets_items_aside_by_path() {
        let parsed = Config::parse(
            "wasm = true\n[island]\nfunctions = [\"codec::tables::decode\"]\nmodules = [\"codec::simd\"]\n",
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
        let translation = parsed.map(|config| config.translation);
        assert_eq!(
            translation
                .as_ref()
                .map(|translation| translation.build.integers),
            Ok(Some(Integers::Wrapping))
        );
        assert_eq!(
            translation.map(|translation| translation
                .modules
                .into_iter()
                .map(|scoped| (scoped.module.to_string(), scoped.settings.integers))
                .collect::<Vec<_>>()),
            Ok(vec![("codec::money".to_owned(), Some(Integers::Checked))])
        );
    }

    #[test]
    fn config_refuses_a_decision_or_strategy_it_does_not_know_and_says_where() {
        assert_eq!(
            Config::parse("[translation]\nintegers = \"saturating\"\n"),
            Err("`translation`: `saturating` is no strategy of `integers`: its strategies are `wrapping`, `checked`, `bigint` and `number-unchecked`".to_owned())
        );
        assert_eq!(
            Config::parse("[translation.modules.\"codec::money\"]\nnumbers = \"wrapping\"\n"),
            Err("`translation.modules.\"codec::money\"`: `numbers` is no translation decision: the decisions are `integers`, `bounds`, `f32`, `equality`, `fieldless`, `tag`, `formatting`, `naming`, `imports`, `runtime`, `panics` and `strings`".to_owned())
        );
        assert_eq!(
            Config::parse("[translation]\nintegers = true\n"),
            Err("`translation.integers` is a strategy, written as a string".to_owned())
        );
    }
}

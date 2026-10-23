//! The translation decisions a build configures (whitepaper §4): `[translation]` in
//! `rydshift.toml` for every crate of the build, a table of it for a module, and
//! `#[rydshift::translate(..)]` on an item or a module. Each is read once into `Settings` of
//! typed strategies. A construct is translated with the setting of the innermost scope that
//! has one, out to the default.

mod settings;
mod strategy;

use serde::{Deserialize, Serialize};

pub use settings::Settings;
pub use strategy::{
    Bounds, Equality, Fieldless, Formatting, Imports, Integers, Names, Panics, Single, Strings, Tag,
};

use crate::ir::{IntegerHolding, Interface, Program};
use crate::island::path::ItemPath;

/// `a`, `a` and `b`, or `a`, `b` and `c`, each in backticks.
pub(crate) fn listed(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    match quoted.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// What a table of `[translation.modules]` sets, and the module it names.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ModuleSettings {
    pub module: ItemPath,
    pub settings: Settings,
}

/// What `rydshift.toml` decides of the build's translation.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Translation {
    /// `[translation]`, for every crate of the build.
    pub build: Settings,
    /// `[translation.modules."<path>"]`, each for the module its path names.
    pub modules: Vec<ModuleSettings>,
}

impl Translation {
    /// How every crate of the build holds its integers.
    pub fn integers(&self) -> IntegerHolding {
        match self.build.integers {
            Some(Integers::Bigint) => IntegerHolding::Bigint,
            Some(Integers::NumberUnchecked) => IntegerHolding::Number,
            Some(Integers::Wrapping | Integers::Checked) | None => IntegerHolding::Exact,
        }
    }

    /// What a published translation shares with the program that imports it.
    pub fn interface(&self) -> Interface {
        Interface {
            integers: self.integers(),
            names: self.build.names.unwrap_or(Names::Camel),
            runtime: self
                .build
                .runtime
                .as_ref()
                .map(|specifier| specifier.0.clone()),
        }
    }

    /// What every crate of the build decides alike. A panic does what `profile` asks, the
    /// `panic` of the profile the crate is compiled with, unless `[translation]` says.
    pub fn program(&self, profile: Panics) -> Program {
        let Interface {
            integers,
            names,
            runtime,
        } = self.interface();
        Program {
            integers,
            names,
            imports: self.build.imports.unwrap_or(Imports::Ts),
            runtime,
            panics: self.build.panics.unwrap_or(profile),
            strings: self.build.strings.unwrap_or(Strings::Utf8),
        }
    }

    /// What decides the translation of the crate called `crate_name`.
    pub fn of_crate(&self, crate_name: &str) -> Translation {
        Translation {
            build: self.build.clone(),
            modules: self
                .modules
                .iter()
                .filter(|scoped| scoped.module.crate_name == crate_name)
                .cloned()
                .collect(),
        }
    }

    /// What the build decides away from the defaults, and where, a line for each scope.
    pub fn report(&self) -> Vec<String> {
        let build = (!self.build.is_empty()).then(|| {
            format!(
                "`[translation]` translates every crate of the build with {}",
                self.build.written().join(", ")
            )
        });
        build
            .into_iter()
            .chain(self.modules.iter().map(|scoped| {
                format!(
                    "`[translation.modules.\"{}\"]` translates the module with {}",
                    scoped.module,
                    scoped.settings.written().join(", ")
                )
            }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Integers, Settings};

    #[test]
    fn a_scope_sets_a_strategy_by_its_name() {
        let mut settings = Settings::default();
        assert_eq!(settings.set("integers", "wrapping"), Ok(()));
        assert_eq!(settings.integers, Some(Integers::Wrapping));
        assert_eq!(
            settings.written(),
            vec!["integers = \"wrapping\"".to_owned()]
        );
    }

    #[test]
    fn a_narrower_scope_keeps_what_is_its_own_and_not_what_is_the_program_s() {
        use super::{Bounds, Panics};
        let mut settings = Settings::default();
        assert_eq!(settings.set("bounds", "unchecked"), Ok(()));
        assert_eq!(settings.set("panics", "abort"), Ok(()));
        assert_eq!(settings.build_only(), Some("panics = \"abort\"".to_owned()));
        let scoped = settings.scoped();
        assert_eq!(scoped.bounds, Some(Bounds::Unchecked));
        assert_eq!(scoped.panics, None);
        assert_eq!(settings.panics, Some(Panics::Abort));
    }

    #[test]
    fn what_names_no_decision_or_strategy_is_refused_with_what_there_is() {
        let mut settings = Settings::default();
        assert_eq!(
            settings.set("integer", "wrapping"),
            Err("`integer` is no translation decision: the decisions are `integers`, `bounds`, `f32`, `equality`, `fieldless`, `tag`, `formatting`, `naming`, `imports`, `runtime`, `panics` and `strings`".to_owned())
        );
        assert_eq!(
            settings.set("integers", "saturating"),
            Err("`saturating` is no strategy of `integers`: its strategies are `wrapping`, `checked`, `bigint` and `number-unchecked`".to_owned())
        );
        assert_eq!(settings.set("integers", "checked"), Ok(()));
        assert_eq!(
            settings.set("integers", "wrapping"),
            Err("`integers` is set twice".to_owned())
        );
    }

    #[test]
    fn the_report_names_each_scope_that_decides_away_from_the_defaults() {
        use super::{ModuleSettings, Translation};
        use crate::island::path::ItemPath;
        assert!(Translation::default().report().is_empty());
        let translation = Translation {
            build: Settings {
                integers: Some(Integers::Wrapping),
                ..Settings::default()
            },
            modules: vec![ModuleSettings {
                module: ItemPath {
                    crate_name: "codec".to_owned(),
                    segments: vec!["money".to_owned()],
                },
                settings: Settings {
                    integers: Some(Integers::Checked),
                    ..Settings::default()
                },
            }],
        };
        assert_eq!(
            translation.report(),
            vec![
                "`[translation]` translates every crate of the build with integers = \"wrapping\"".to_owned(),
                "`[translation.modules.\"codec::money\"]` translates the module with integers = \"checked\"".to_owned(),
            ]
        );
    }

    #[test]
    fn an_inner_scope_keeps_what_it_sets_and_takes_the_rest_from_outside() {
        let outer = Settings {
            integers: Some(Integers::Checked),
            ..Settings::default()
        };
        let inner = Settings {
            integers: Some(Integers::Wrapping),
            ..Settings::default()
        };
        assert_eq!(inner.within(&outer).integers, Some(Integers::Wrapping));
        assert_eq!(
            Settings::default().within(&outer).integers,
            Some(Integers::Checked)
        );
    }
}

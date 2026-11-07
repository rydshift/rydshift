//! The translation decisions a build configures (whitepaper §4): `[translation]` in
//! `rydshift.toml` for every crate of the build, a table of it for a module, and
//! `#[rydshift_tool::translate(..)]` on an item or a module. The driver's decisions are Rust's
//! semantics; a back end declares its own, how its output is written, and the driver reads both
//! from every scope alike. A construct is translated with the setting of the innermost scope that
//! has one, out to the default.

mod declared;
mod settings;
mod strategy;

pub use declared::{BOUNDS, Declared, INTEGERS, PANICS, Scope, Values, driver_decisions};
use serde::{Deserialize, Serialize};
pub use settings::Settings;
pub use strategy::{Bounds, Integers, Panics, Strategy};

use crate::Program;
use crate::decisions::Chosen;
use crate::island::path::ItemPath;

/// `a`, `a` and `b`, or `a`, `b` and `c`, each in backticks.
pub fn listed(names: &[&str]) -> String {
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

/// What `rydshift.toml` decides of the build's translation, and the decisions the back end
/// declares, which every scope is read against.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Translation {
    /// `[translation]`, for every crate of the build.
    pub build: Settings,
    /// `[translation.modules."<path>"]`, each for the module its path names.
    pub modules: Vec<ModuleSettings>,
    /// What the back end declares.
    pub declared: Vec<Declared>,
}

impl Translation {
    /// What nothing configures, for a back end that declares `declared`.
    pub fn of_back_end(declared: Vec<Declared>) -> Translation {
        Translation {
            declared,
            ..Translation::default()
        }
    }

    /// What a published translation shares with the program that imports it.
    pub fn interface(&self) -> Chosen {
        self.build.interface(&self.declared)
    }

    /// What every crate of the build decides alike. A panic does what `profile` asks, the
    /// `panic` of the profile the crate is compiled with, unless `[translation]` says.
    pub fn program(&self, profile: Panics) -> Program {
        Program {
            panics: self.build.strategy(PANICS).unwrap_or(profile),
            chosen: self.build.program_chosen(&self.declared),
            string_capacity: crate::capacity::StringCapacity::Unobserved,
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
            declared: self.declared.clone(),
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
    use super::{Bounds, Declared, Integers, Panics, Scope, Settings, Strategy};

    crate::strategies! {
        Holding {
            Exact => "exact";
            Bigint => "bigint";
        }
    }

    /// What a back end might declare: a decision of the program's, shared with what imports a
    /// published translation, and one any scope sets.
    fn declared() -> Vec<Declared> {
        vec![
            Declared::strategies(
                "holding",
                Scope::Program { interface: true },
                Some(Holding::Exact),
            ),
            Declared::text("runtime", "a module specifier", Scope::Narrowable),
        ]
    }

    #[test]
    fn a_scope_sets_a_strategy_by_its_name() {
        let mut settings = Settings::default();
        assert_eq!(settings.set("integers", "wrapping", &declared()), Ok(()));
        assert_eq!(settings.strategy("integers"), Some(Integers::Wrapping));
        assert_eq!(
            settings.written(),
            vec!["integers = \"wrapping\"".to_owned()]
        );
    }

    #[test]
    fn a_narrower_scope_keeps_what_is_its_own_and_not_what_is_the_program_s() {
        let declared = declared();
        let mut settings = Settings::default();
        assert_eq!(settings.set("bounds", "unchecked", &declared), Ok(()));
        assert_eq!(settings.set("panics", "abort", &declared), Ok(()));
        assert_eq!(settings.set("holding", "bigint", &declared), Ok(()));
        assert_eq!(
            settings.build_only(&declared),
            Some("holding = \"bigint\"".to_owned())
        );
        let scoped = settings.scoped(&declared);
        assert_eq!(scoped.strategy("bounds"), Some(Bounds::Unchecked));
        assert_eq!(scoped.strategy::<Panics>("panics"), None);
        assert_eq!(scoped.strategy::<Holding>("holding"), None);
        assert_eq!(settings.strategy("panics"), Some(Panics::Abort));
    }

    #[test]
    fn what_names_no_decision_or_strategy_is_refused_with_what_there_is() {
        let declared = declared();
        let mut settings = Settings::default();
        assert_eq!(
            settings.set("integer", "wrapping", &declared),
            Err("`integer` is no translation decision: the decisions are `integers`, `bounds`, `panics`, `holding` and `runtime`".to_owned())
        );
        assert_eq!(
            settings.set("integers", "saturating", &declared),
            Err("`saturating` is no strategy of `integers`: its strategies are `wrapping`, `checked` and `unchecked`".to_owned())
        );
        assert_eq!(
            settings.set("runtime", " spaced", &declared),
            Err("` spaced` is not a module specifier, which `runtime` is set to".to_owned())
        );
        assert_eq!(settings.set("integers", "checked", &declared), Ok(()));
        assert_eq!(
            settings.set("integers", "wrapping", &declared),
            Err("`integers` is set twice".to_owned())
        );
    }

    #[test]
    fn the_back_end_is_handed_what_is_set_of_its_own_decisions_and_the_interface_drops_defaults() {
        let declared = declared();
        let mut settings = Settings::default();
        assert_eq!(settings.set("holding", "exact", &declared), Ok(()));
        assert_eq!(settings.set("runtime", "@scope/runtime", &declared), Ok(()));
        assert_eq!(settings.set("integers", "checked", &declared), Ok(()));
        let program = settings.program_chosen(&declared);
        assert_eq!(program.get("holding"), Some("exact"));
        assert_eq!(program.get("runtime"), None);
        assert_eq!(program.get("integers"), None);
        assert_eq!(
            settings.narrowed_chosen(&declared).get("runtime"),
            Some("@scope/runtime")
        );
        assert!(settings.interface(&declared).is_empty());
        let mut bigint = Settings::default();
        assert_eq!(bigint.set("holding", "bigint", &declared), Ok(()));
        assert_eq!(bigint.interface(&declared).get("holding"), Some("bigint"));
    }

    #[test]
    fn the_report_names_each_scope_that_decides_away_from_the_defaults() {
        use super::{ModuleSettings, Translation};
        use crate::island::path::ItemPath;
        assert!(Translation::default().report().is_empty());
        let mut build = Settings::default();
        assert_eq!(build.set("integers", "wrapping", &[]), Ok(()));
        let mut money = Settings::default();
        assert_eq!(money.set("integers", "checked", &[]), Ok(()));
        let translation = Translation {
            build,
            modules: vec![ModuleSettings {
                module: ItemPath {
                    crate_name: "codec".to_owned(),
                    segments: vec!["money".to_owned()],
                },
                settings: money,
            }],
            declared: Vec::new(),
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
        let mut outer = Settings::default();
        assert_eq!(outer.set("integers", "checked", &[]), Ok(()));
        assert_eq!(outer.set("bounds", "unchecked", &[]), Ok(()));
        let mut inner = Settings::default();
        assert_eq!(inner.set("integers", "wrapping", &[]), Ok(()));
        let within = inner.within(&outer);
        assert_eq!(within.strategy("integers"), Some(Integers::Wrapping));
        assert_eq!(within.strategy("bounds"), Some(Bounds::Unchecked));
        assert_eq!(
            Settings::default().within(&outer).strategy("integers"),
            Some(Integers::Checked)
        );
    }

    #[test]
    fn a_strategy_is_written_as_it_is_read() {
        for strategy in Integers::ALL {
            assert_eq!(Integers::parse(strategy.as_text()), Some(*strategy));
        }
    }
}

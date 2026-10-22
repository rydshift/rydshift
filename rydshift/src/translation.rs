//! The translation decisions a build configures (whitepaper §4): `[translation]` in
//! `rydshift.toml` for every crate of the build, a table of it for a module, and
//! `#[rydshift::translate(..)]` on an item or a module. Each is read once into `Settings` of
//! typed strategies. A construct is translated with the setting of the innermost scope that
//! has one, out to the default.

use serde::{Deserialize, Serialize};

use crate::ir::PointerSized;
use crate::island::path::ItemPath;

/// What an integer operation that overflows does, or how integers are held.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Integers {
    /// It wraps around, as a release build's does.
    Wrapping,
    /// It panics, as a debug build's does.
    Checked,
    /// `isize` and `usize` are bigints, as the wider integers are, so every integer is exact;
    /// an overflow does what the crate's profile says.
    Bigint,
}

impl Integers {
    const ALL: [Integers; 3] = [Integers::Wrapping, Integers::Checked, Integers::Bigint];

    pub const fn as_str(self) -> &'static str {
        match self {
            Integers::Wrapping => "wrapping",
            Integers::Checked => "checked",
            Integers::Bigint => "bigint",
        }
    }

    /// Whether it decides how values are held, which every crate of a program shares: it is
    /// set in `[translation]` alone, since a value made in one scope is read in another.
    pub const fn is_representation(self) -> bool {
        match self {
            Integers::Wrapping | Integers::Checked => false,
            Integers::Bigint => true,
        }
    }
}

/// A decision a scope can set, by its key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    Integers,
}

impl Decision {
    const ALL: [Decision; 1] = [Decision::Integers];

    pub const fn as_str(self) -> &'static str {
        match self {
            Decision::Integers => "integers",
        }
    }

    fn parse(key: &str) -> Option<Decision> {
        Decision::ALL
            .into_iter()
            .find(|decision| decision.as_str() == key)
    }

    /// The strategies of the decision, as a scope writes them.
    fn strategies(self) -> Vec<&'static str> {
        match self {
            Decision::Integers => Integers::ALL
                .iter()
                .map(|strategy| strategy.as_str())
                .collect(),
        }
    }
}

/// What one scope sets: every decision it leaves unset is its enclosing scope's.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub integers: Option<Integers>,
}

impl Settings {
    /// Sets the decision `key` to the strategy `value`, as a scope writes them.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let Some(decision) = Decision::parse(key) else {
            let known: Vec<&str> = Decision::ALL
                .iter()
                .map(|decision| decision.as_str())
                .collect();
            return Err(format!(
                "`{key}` is no translation decision: the decisions are {}",
                listed(&known)
            ));
        };
        let unknown = || {
            format!(
                "`{value}` is no strategy of `{key}`: its strategies are {}",
                listed(&decision.strategies())
            )
        };
        match decision {
            Decision::Integers => {
                let strategy = Integers::ALL
                    .into_iter()
                    .find(|strategy| strategy.as_str() == value)
                    .ok_or_else(unknown)?;
                if self.integers.replace(strategy).is_some() {
                    return Err(format!("`{key}` is set twice"));
                }
            }
        }
        Ok(())
    }

    /// These settings, with what they leave unset taken from `outer`.
    pub fn within(&self, outer: &Settings) -> Settings {
        Settings {
            integers: self.integers.or(outer.integers),
        }
    }

    pub fn is_empty(&self) -> bool {
        self == &Settings::default()
    }

    /// The first decision these settings set that decides how values are held, as written.
    pub fn representation(&self) -> Option<String> {
        self.integers
            .filter(|integers| integers.is_representation())
            .map(|integers| {
                format!(
                    "{} = \"{}\"",
                    Decision::Integers.as_str(),
                    integers.as_str()
                )
            })
    }

    /// Each decision these settings set, as a scope writes it.
    pub fn written(&self) -> Vec<String> {
        self.integers
            .map(|integers| {
                format!(
                    "{} = \"{}\"",
                    Decision::Integers.as_str(),
                    integers.as_str()
                )
            })
            .into_iter()
            .collect()
    }
}

/// `a`, `a` and `b`, or `a`, `b` and `c`, each in backticks.
fn listed(names: &[&str]) -> String {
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
    /// How every crate of the build holds `isize` and `usize`.
    pub fn pointer_sized(&self) -> PointerSized {
        match self.build.integers {
            Some(Integers::Bigint) => PointerSized::Bigint,
            Some(Integers::Wrapping | Integers::Checked) | None => PointerSized::Number,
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
    fn what_names_no_decision_or_strategy_is_refused_with_what_there_is() {
        let mut settings = Settings::default();
        assert_eq!(
            settings.set("integer", "wrapping"),
            Err("`integer` is no translation decision: the decisions are `integers`".to_owned())
        );
        assert_eq!(
            settings.set("integers", "saturating"),
            Err("`saturating` is no strategy of `integers`: its strategies are `wrapping`, `checked` and `bigint`".to_owned())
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
            },
            modules: vec![ModuleSettings {
                module: ItemPath {
                    crate_name: "codec".to_owned(),
                    segments: vec!["money".to_owned()],
                },
                settings: Settings {
                    integers: Some(Integers::Checked),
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
        };
        let inner = Settings {
            integers: Some(Integers::Wrapping),
        };
        assert_eq!(inner.within(&outer).integers, Some(Integers::Wrapping));
        assert_eq!(
            Settings::default().within(&outer).integers,
            Some(Integers::Checked)
        );
    }
}

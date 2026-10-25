//! The decisions there are: the driver's, which are Rust's semantics, and those a back end
//! declares, which are how its output is written. The driver reads both from every scope alike.

use serde::{Deserialize, Serialize};

use super::Strategy;
use super::strategy::{Bounds, Integers, Panics};

/// The key `integers` is set by.
pub const INTEGERS: &str = "integers";
/// The key `bounds` is set by.
pub const BOUNDS: &str = "bounds";
/// The key `panics` is set by.
pub const PANICS: &str = "panics";

/// A decision: the key a scope sets it by, what it can be set to, and which scopes can.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    pub key: String,
    pub values: Values,
    pub scope: Scope,
    /// What it is where no scope sets it, when that is one value: `integers` and `panics` do
    /// what the crate's profile says.
    pub default: Option<String>,
}

/// What a decision can be set to.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Values {
    /// One of these strategies.
    Strategies(Vec<String>),
    /// Any text with no space around it: `what` says what it is, for a message.
    Text { what: String },
}

/// Which scopes can set a decision.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    /// `[translation]` alone, since every crate of the program shares it: it decides how values
    /// are held, how the output's files are linked, or what the runtime does. With `interface`,
    /// a published translation shares it with the program that imports it too.
    Program { interface: bool },
    /// Any scope: an item is translated with the innermost that sets it.
    Narrowable,
}

impl Declared {
    /// A decision whose strategies are those of `S`, `default` where no scope sets it.
    pub fn strategies<S: Strategy>(key: &str, scope: Scope, default: Option<S>) -> Declared {
        Declared {
            key: key.to_owned(),
            values: Values::Strategies(S::named().into_iter().map(str::to_owned).collect()),
            scope,
            default: default.map(|strategy| strategy.as_text().to_owned()),
        }
    }

    /// A decision set to any text, unset where no scope sets it.
    pub fn text(key: &str, what: &str, scope: Scope) -> Declared {
        Declared {
            key: key.to_owned(),
            values: Values::Text {
                what: what.to_owned(),
            },
            scope,
            default: None,
        }
    }

    /// Whether `[translation]` alone can set it.
    pub fn is_program(&self) -> bool {
        matches!(self.scope, Scope::Program { .. })
    }

    /// Whether `value` is what it is where no scope sets it.
    pub fn is_default(&self, value: &str) -> bool {
        self.default.as_deref() == Some(value)
    }

    /// Checks `value`, as a scope writes it.
    pub fn check(&self, value: &str) -> Result<(), String> {
        match &self.values {
            Values::Strategies(strategies) if strategies.iter().any(|known| known == value) => {
                Ok(())
            }
            Values::Strategies(strategies) => {
                let named: Vec<&str> = strategies.iter().map(String::as_str).collect();
                Err(format!(
                    "`{value}` is no strategy of `{}`: its strategies are {}",
                    self.key,
                    super::listed(&named)
                ))
            }
            Values::Text { .. } if !value.is_empty() && value.trim() == value => Ok(()),
            Values::Text { what } => Err(format!(
                "`{value}` is not {what}, which `{}` is set to",
                self.key
            )),
        }
    }
}

/// The driver's decisions: what integers and bounds do, which any scope can narrow, and what a
/// panic does, which is the program's.
pub fn driver_decisions() -> [Declared; 3] {
    [
        Declared::strategies::<Integers>(INTEGERS, Scope::Narrowable, None),
        Declared::strategies(BOUNDS, Scope::Narrowable, Some(Bounds::Checked)),
        Declared::strategies::<Panics>(PANICS, Scope::Program { interface: false }, None),
    ]
}

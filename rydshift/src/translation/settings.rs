//! What one scope sets of each decision.

use serde::{Deserialize, Serialize};

use super::listed;
use super::strategy::{
    Bounds, Equality, Fieldless, Formatting, Imports, Integers, Names, Panics, Single, Specifier,
    Strategy, Strings, Tag,
};

/// `Settings`, a field of a strategy for each decision, by the key a scope sets it by.
macro_rules! settings {
    ($($(#[$meta:meta])* $field:ident: $strategy:ty => $key:literal,)+) => {
        /// What one scope sets: every decision it leaves unset is its enclosing scope's.
        #[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
        #[serde(deny_unknown_fields)]
        pub struct Settings {
            $($(#[$meta])* pub $field: Option<$strategy>,)+
        }

        /// The keys of the decisions.
        const KEYS: &[&str] = &[$($key,)+];

        impl Settings {
            /// Sets the decision `key` to the strategy `value`, as a scope writes them.
            pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
                match key {
                    $($key => set_one(&mut self.$field, key, value),)+
                    _ => Err(format!(
                        "`{key}` is no translation decision: the decisions are {}",
                        listed(KEYS)
                    )),
                }
            }

            /// These settings, with what they leave unset taken from `outer`.
            pub fn within(&self, outer: &Settings) -> Settings {
                Settings {
                    $($field: self.$field.clone().or_else(|| outer.$field.clone()),)+
                }
            }

            /// Each decision these settings set, as a scope writes it.
            pub fn written(&self) -> Vec<String> {
                let mut written = Vec::new();
                $(if let Some(strategy) = &self.$field {
                    written.push(format!("{} = \"{}\"", $key, strategy.as_text()));
                })+
                written
            }

            /// The first decision these settings set that is the program's, as written.
            pub fn build_only(&self) -> Option<String> {
                $(if let Some(strategy) = self.$field.as_ref().filter(|strategy| strategy.build_only()) {
                    return Some(format!("{} = \"{}\"", $key, strategy.as_text()));
                })+
                None
            }

            /// These settings without what is the program's.
            pub fn scoped(&self) -> Settings {
                Settings {
                    $($field: self.$field.clone().filter(|strategy| !strategy.build_only()),)+
                }
            }
        }
    };
}

/// Sets `field`, the decision `key`, to the strategy `value`, once.
fn set_one<S: Strategy>(field: &mut Option<S>, key: &str, value: &str) -> Result<(), String> {
    let Some(strategy) = S::parse(value) else {
        return Err(format!(
            "`{value}` is no strategy of `{key}`: its strategies are {}",
            listed(&S::named())
        ));
    };
    if field.replace(strategy).is_some() {
        return Err(format!("`{key}` is set twice"));
    }
    Ok(())
}

settings! {
    integers: Integers => "integers",
    /// Whether indexing and unwrapping check what they reach.
    bounds: Bounds => "bounds",
    /// How an `f32` is computed.
    single: Single => "f32",
    /// What `==` and `!=` compare.
    equality: Equality => "equality",
    /// How the values of an enum whose variants hold nothing are written.
    fieldless: Fieldless => "fieldless",
    /// The key a value of an enum carries the name of its variant under.
    tag: Tag => "tag",
    /// How `format_args!` is written.
    formatting: Formatting => "formatting",
    /// How a Rust name is written in the output.
    names: Names => "naming",
    /// How a module of the output names the modules it imports.
    imports: Imports => "imports",
    /// What generated code imports the runtime by.
    runtime: Specifier => "runtime",
    /// What a panic does.
    panics: Panics => "panics",
    /// What text is measured in.
    strings: Strings => "strings",
}

impl Settings {
    pub fn is_empty(&self) -> bool {
        self == &Settings::default()
    }
}

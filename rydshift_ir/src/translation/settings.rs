//! What one scope sets of each decision.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::declared::{Declared, Scope, driver_decisions};
use super::{Strategy, listed};
use crate::decisions::Chosen;

/// What one scope sets, each decision by its key as the scope writes it: every decision it
/// leaves unset is its enclosing scope's. Each is checked against the decision as it is set.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
#[serde(transparent)]
pub struct Settings(BTreeMap<String, String>);

impl Settings {
    /// Sets the decision `key` to `value`, as a scope writes them, where the back end declares
    /// `declared` beside the driver's decisions.
    pub fn set(&mut self, key: &str, value: &str, declared: &[Declared]) -> Result<(), String> {
        let driver = driver_decisions();
        let Some(decision) = driver
            .iter()
            .chain(declared)
            .find(|decision| decision.key == key)
        else {
            let keys: Vec<&str> = driver
                .iter()
                .chain(declared)
                .map(|decision| decision.key.as_str())
                .collect();
            return Err(format!(
                "`{key}` is no translation decision: the decisions are {}",
                listed(&keys)
            ));
        };
        decision.check(value)?;
        if self.0.insert(key.to_owned(), value.to_owned()).is_some() {
            return Err(format!("`{key}` is set twice"));
        }
        Ok(())
    }

    /// The strategy the decision `key` is set to, when it is set.
    pub fn strategy<S: Strategy>(&self, key: &str) -> Option<S> {
        self.0.get(key).and_then(|value| S::parse(value))
    }

    /// These settings, with what they leave unset taken from `outer`.
    pub fn within(&self, outer: &Settings) -> Settings {
        let mut within = outer.0.clone();
        within.extend(self.0.clone());
        Settings(within)
    }

    /// Each decision these settings set, as a scope writes it.
    pub fn written(&self) -> Vec<String> {
        self.0
            .iter()
            .map(|(key, value)| format!("{key} = \"{value}\""))
            .collect()
    }

    /// The first decision these settings set that is the program's, as written.
    pub fn build_only(&self, declared: &[Declared]) -> Option<String> {
        self.0
            .iter()
            .find(|(key, _)| is_program(key, declared))
            .map(|(key, value)| format!("{key} = \"{value}\""))
    }

    /// These settings without what is the program's.
    pub fn scoped(&self, declared: &[Declared]) -> Settings {
        Settings(
            self.0
                .iter()
                .filter(|(key, _)| !is_program(key, declared))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        )
    }

    /// What these settings set of the back end's decisions `declared` that are the program's.
    pub fn program_chosen(&self, declared: &[Declared]) -> Chosen {
        self.chosen(declared, Declared::is_program)
    }

    /// What these settings set of the back end's decisions `declared` that any scope can set.
    pub fn narrowed_chosen(&self, declared: &[Declared]) -> Chosen {
        self.chosen(declared, |decision| !decision.is_program())
    }

    fn chosen(&self, declared: &[Declared], of: impl Fn(&Declared) -> bool) -> Chosen {
        Chosen::new(
            declared
                .iter()
                .filter(|decision| of(decision))
                .filter_map(|decision| {
                    let value = self.0.get(&decision.key)?;
                    Some((decision.key.clone(), value.clone()))
                }),
        )
    }

    /// What these settings set of the back end's decisions that a published translation shares
    /// with the program that imports it, but what is set to its default.
    pub fn interface(&self, declared: &[Declared]) -> Chosen {
        Chosen::new(
            declared
                .iter()
                .filter(|decision| decision.scope == Scope::Program { interface: true })
                .filter_map(|decision| {
                    let value = self.0.get(&decision.key)?;
                    (!decision.is_default(value)).then(|| (decision.key.clone(), value.clone()))
                }),
        )
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Whether the decision `key` is set in `[translation]` alone.
fn is_program(key: &str, declared: &[Declared]) -> bool {
    driver_decisions()
        .iter()
        .chain(declared)
        .any(|decision| decision.key == key && decision.is_program())
}

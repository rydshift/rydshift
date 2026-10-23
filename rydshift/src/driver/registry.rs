//! Translations of crates published as packages of the output language. A dependency the
//! registry has a translation of, for its version, its features and the conventions this
//! compiler generates code by, is imported from that package; any other is translated in the
//! build.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::codegen::typescript::CONVENTIONS;
use crate::ir::{IntegerHolding, Interface};
use crate::link::ItemPath;
use crate::translation::Names;

/// Names a registry to read in place of the one built into rydshift.
pub(super) const REGISTRY_ENV: &str = "RYDSHIFT_REGISTRY";

/// The registry rydshift is built with.
const BUILT_IN: &str = include_str!("../../../registry.toml");

/// A registry as it is written.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Written {
    #[serde(default, rename = "crate")]
    crates: Vec<Entry>,
}

/// The published translation of one version of a crate.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    name: String,
    version: String,
    #[serde(default)]
    features: Vec<String>,
    conventions: u32,
    /// What generated code imports the package by.
    pub(super) specifier: String,
    /// The crate's items the published translation does not have, which the compiler that
    /// published it could not translate, by their paths.
    #[serde(default)]
    absent: Vec<String>,
    /// How the translation holds its integers: a program imports one only where it holds them
    /// alike, since their values cross between the two.
    #[serde(default)]
    integers: IntegerHolding,
    /// How the translation writes Rust's names, which the program's code names it by.
    #[serde(default = "camel")]
    naming: Names,
    /// What the translation imports the runtime by, which the program imports it by too: a
    /// program has one runtime.
    #[serde(default)]
    runtime: Option<String>,
}

/// The names of an entry that says nothing of them.
fn camel() -> Names {
    Names::Camel
}

impl Entry {
    /// What the published translation shares with the program that imports it.
    fn interface(&self) -> Interface {
        Interface {
            integers: self.integers,
            names: self.naming,
            runtime: self.runtime.clone(),
        }
    }

    /// The items the published translation does not have.
    pub(super) fn absent(&self) -> Result<BTreeSet<ItemPath>, String> {
        self.absent
            .iter()
            .map(|path| {
                parse_path(path).ok_or_else(|| {
                    format!(
                        "rydshift: the registry's entry of `{}` {} names `{path}` as an absent item, which is not a path from a crate's root",
                        self.name, self.version
                    )
                })
            })
            .collect()
    }
}

/// The published translations a build can import.
pub(super) struct Registry {
    crates: Vec<Entry>,
}

impl Registry {
    /// The text of the registry the build reads: the file `RYDSHIFT_REGISTRY` names, or the one
    /// built into rydshift.
    pub(super) fn text() -> Result<String, String> {
        match std::env::var_os(REGISTRY_ENV) {
            Some(path) => std::fs::read_to_string(&path).map_err(|error| {
                format!(
                    "rydshift: cannot read the registry at {}: {error}",
                    std::path::Path::new(&path).display()
                )
            }),
            None => Ok(BUILT_IN.to_owned()),
        }
    }

    pub(super) fn load() -> Result<Registry, String> {
        Registry::parse(&Registry::text()?)
    }

    fn parse(text: &str) -> Result<Registry, String> {
        let written: Written = toml::from_str(text)
            .map_err(|error| format!("rydshift: the registry cannot be read: {error}"))?;
        Ok(Registry {
            crates: written.crates,
        })
    }

    /// The published translation of version `version` of the crate `name`, built with
    /// `features`, by code that is named and called as this compiler's is.
    pub(super) fn find(
        &self,
        name: &str,
        version: &str,
        features: &[String],
        interface: &Interface,
    ) -> Option<&Entry> {
        let wanted: BTreeSet<&str> = features.iter().map(String::as_str).collect();
        self.crates.iter().find(|entry| {
            entry.name == name
                && entry.version == version
                && entry.conventions == CONVENTIONS
                && entry.interface() == *interface
                && entry
                    .features
                    .iter()
                    .map(String::as_str)
                    .collect::<BTreeSet<_>>()
                    == wanted
        })
    }
}

/// An item's path as the registry writes it, which starts at the crate's root: `::shapes::area`.
fn parse_path(written: &str) -> Option<ItemPath> {
    let rest = written.strip_prefix("::")?;
    (!rest.is_empty() && !rest.starts_with("::")).then(|| ItemPath(written.to_owned()))
}

/// The registry entry of a crate a build packaged, as it is written.
pub(super) fn entry_text(
    name: &str,
    version: &str,
    features: &[String],
    specifier: &str,
    absent: &[ItemPath],
    interface: &Interface,
) -> Result<String, String> {
    let quoted = |text: &str| {
        serde_json::to_string(text).map_err(|error| format!("cannot write the entry: {error}"))
    };
    let list = |items: &mut dyn Iterator<Item = String>| -> Result<String, String> {
        let quoted: Vec<String> = items.map(|item| quoted(&item)).collect::<Result<_, _>>()?;
        Ok(format!("[{}]", quoted.join(", ")))
    };
    // An entry says what differs from a translation of the defaults.
    let mut shared = String::new();
    if interface.integers != IntegerHolding::Exact {
        shared.push_str(&format!(
            "integers = {}\n",
            quoted(interface.integers.as_str())?
        ));
    }
    if interface.names != Names::Camel {
        shared.push_str(&format!("naming = {}\n", quoted(interface.names.as_str())?));
    }
    if let Some(runtime) = &interface.runtime {
        shared.push_str(&format!("runtime = {}\n", quoted(runtime)?));
    }
    Ok(format!(
        "[[crate]]\nname = {}\nversion = {}\nfeatures = {}\nconventions = {CONVENTIONS}\nspecifier = {}\nabsent = {}\n{shared}",
        quoted(name)?,
        quoted(version)?,
        list(&mut features.iter().cloned())?,
        quoted(specifier)?,
        list(&mut absent.iter().map(|path| path.0.clone()))?,
    ))
}

#[cfg(test)]
mod tests {
    use super::{Registry, entry_text, parse_path};
    use crate::codegen::typescript::CONVENTIONS;
    use crate::ir::{IntegerHolding, Interface};
    use crate::link::ItemPath;
    use crate::translation::Names;

    /// What a translation of the defaults shares with its program.
    fn defaults() -> Interface {
        Interface {
            integers: IntegerHolding::Exact,
            names: Names::Camel,
            runtime: None,
        }
    }

    #[test]
    fn the_built_in_registry_reads() {
        assert!(Registry::parse(super::BUILT_IN).is_ok());
    }

    #[test]
    fn an_entry_written_for_a_package_is_found_for_its_crate_alone() {
        let key = ItemPath("::tables::{impl#1}::lookup".to_owned());
        let text = entry_text(
            "codec",
            "1.2.0",
            &["std".to_owned(), "alloc".to_owned()],
            "jsr:@scope/codec@1.2.0",
            std::slice::from_ref(&key),
            &defaults(),
        );
        let registry = text.and_then(|text| Registry::parse(&text));
        let Ok(registry) = registry else {
            panic!("the entry does not read back");
        };
        let found = registry.find(
            "codec",
            "1.2.0",
            &["alloc".to_owned(), "std".to_owned()],
            &defaults(),
        );
        assert_eq!(
            found.map(|entry| entry.specifier.as_str()),
            Some("jsr:@scope/codec@1.2.0")
        );
        assert_eq!(
            found.map(|entry| entry.absent()),
            Some(Ok(std::collections::BTreeSet::from([key])))
        );
        assert!(
            registry
                .find("codec", "1.2.0", &["std".to_owned()], &defaults())
                .is_none()
        );
        assert!(
            registry
                .find(
                    "codec",
                    "1.3.0",
                    &["alloc".to_owned(), "std".to_owned()],
                    &defaults()
                )
                .is_none()
        );
    }

    #[test]
    fn an_absent_item_is_a_path_from_the_crate_root() {
        assert_eq!(
            parse_path("::shapes::area"),
            Some(ItemPath("::shapes::area".to_owned()))
        );
        assert_eq!(parse_path("shapes::area"), None);
        assert_eq!(parse_path("::"), None);
        assert_eq!(parse_path("::::area"), None);
    }

    #[test]
    fn another_compiler_s_conventions_are_not_this_one_s() {
        let text = format!(
            "[[crate]]\nname = \"codec\"\nversion = \"1.0.0\"\nconventions = {}\nspecifier = \"jsr:@scope/codec@1.0.0\"\n",
            CONVENTIONS.saturating_add(1)
        );
        let Ok(registry) = Registry::parse(&text) else {
            panic!("the registry does not read");
        };
        assert!(registry.find("codec", "1.0.0", &[], &defaults()).is_none());
    }

    #[test]
    fn a_translation_shares_how_it_holds_values_names_and_runtime_with_its_program() {
        let shared = [
            Interface {
                integers: IntegerHolding::Bigint,
                ..defaults()
            },
            Interface {
                integers: IntegerHolding::Number,
                ..defaults()
            },
            Interface {
                names: Names::Preserve,
                ..defaults()
            },
            Interface {
                runtime: Some("rydshift-runtime".to_owned()),
                ..defaults()
            },
        ];
        for interface in &shared {
            let text = entry_text(
                "codec",
                "1.2.0",
                &[],
                "jsr:@scope/codec@1.2.0",
                &[],
                interface,
            );
            let Ok(registry) = text.and_then(|text| Registry::parse(&text)) else {
                panic!("the entry does not read back");
            };
            assert!(registry.find("codec", "1.2.0", &[], interface).is_some());
            assert!(registry.find("codec", "1.2.0", &[], &defaults()).is_none());
        }
    }

    #[test]
    fn an_unknown_key_is_an_error() {
        assert!(Registry::parse("[[crate]]\nname = \"codec\"\nsurprise = 1\n").is_err());
    }
}

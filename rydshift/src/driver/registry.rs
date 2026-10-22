//! Translations of crates published as packages of the output language. A dependency the
//! registry has a translation of, for its version, its features and the conventions this
//! compiler generates code by, is imported from that package; any other is translated in the
//! build.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::codegen::typescript::CONVENTIONS;
use crate::ir::PointerSized;
use crate::link::ItemPath;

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
    /// How the translation holds `isize` and `usize`: a program imports one only where it
    /// holds them alike, since their values cross between the two.
    #[serde(default)]
    pointer_sized: PointerSized,
}

impl Entry {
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
        pointer_sized: PointerSized,
    ) -> Option<&Entry> {
        let wanted: BTreeSet<&str> = features.iter().map(String::as_str).collect();
        self.crates.iter().find(|entry| {
            entry.name == name
                && entry.version == version
                && entry.conventions == CONVENTIONS
                && entry.pointer_sized == pointer_sized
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
    pointer_sized: PointerSized,
) -> Result<String, String> {
    let quoted = |text: &str| {
        serde_json::to_string(text).map_err(|error| format!("cannot write the entry: {error}"))
    };
    let list = |items: &mut dyn Iterator<Item = String>| -> Result<String, String> {
        let quoted: Vec<String> = items.map(|item| quoted(&item)).collect::<Result<_, _>>()?;
        Ok(format!("[{}]", quoted.join(", ")))
    };
    // Numbers are what an entry that says nothing holds them as.
    let held = match pointer_sized {
        PointerSized::Number => String::new(),
        PointerSized::Bigint => "pointer_sized = \"bigint\"\n".to_owned(),
    };
    Ok(format!(
        "[[crate]]\nname = {}\nversion = {}\nfeatures = {}\nconventions = {CONVENTIONS}\nspecifier = {}\nabsent = {}\n{held}",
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
    use crate::ir::PointerSized;
    use crate::link::ItemPath;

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
            PointerSized::Number,
        );
        let registry = text.and_then(|text| Registry::parse(&text));
        let Ok(registry) = registry else {
            panic!("the entry does not read back");
        };
        let found = registry.find(
            "codec",
            "1.2.0",
            &["alloc".to_owned(), "std".to_owned()],
            PointerSized::Number,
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
                .find("codec", "1.2.0", &["std".to_owned()], PointerSized::Number)
                .is_none()
        );
        assert!(
            registry
                .find(
                    "codec",
                    "1.3.0",
                    &["alloc".to_owned(), "std".to_owned()],
                    PointerSized::Number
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
        assert!(
            registry
                .find("codec", "1.0.0", &[], PointerSized::Number)
                .is_none()
        );
    }

    #[test]
    fn a_translation_holds_pointer_sized_integers_as_the_program_does() {
        let text = entry_text(
            "codec",
            "1.2.0",
            &[],
            "jsr:@scope/codec@1.2.0",
            &[],
            PointerSized::Bigint,
        );
        let Ok(registry) = text.and_then(|text| Registry::parse(&text)) else {
            panic!("the entry does not read back");
        };
        assert!(
            registry
                .find("codec", "1.2.0", &[], PointerSized::Bigint)
                .is_some()
        );
        assert!(
            registry
                .find("codec", "1.2.0", &[], PointerSized::Number)
                .is_none()
        );
    }

    #[test]
    fn an_unknown_key_is_an_error() {
        assert!(Registry::parse("[[crate]]\nname = \"codec\"\nsurprise = 1\n").is_err());
    }
}

//! What a published translation keeps of shared references as the places they were made of, as
//! its registry entry carries it to the programs that import it: its types as the publishing build
//! numbered their items, and each item by its crate's name and its `ItemPath`, which every build
//! of the crate gives it. The importing build names each item by its own id of it
//! (`Type::rekeyed`).

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use serde::{Deserialize, Serialize};

use super::Addressed;
use crate::link::ItemPath;
use crate::symbol::SymbolId;

/// An item as every build of its crate knows it: the crate's name, and the item's path from the
/// crate's root.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PublishedItem {
    pub crate_name: String,
    pub path: ItemPath,
}

/// A published translation's `Addressed`, with each item its types name.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Default, Debug)]
#[serde(deny_unknown_fields)]
pub struct PublishedAddressed {
    /// The set, as the publishing build numbered the items.
    addressed: Addressed,
    /// Each item its types name: the publishing build's id of it, and what every build knows.
    items: Vec<(SymbolId, PublishedItem)>,
}

impl PublishedAddressed {
    /// `addressed`, of a crate a build publishes, with each item its types name as `name` says
    /// every build knows it.
    pub fn of(
        addressed: &Addressed,
        name: &mut dyn FnMut(SymbolId) -> Result<PublishedItem, String>,
    ) -> Result<PublishedAddressed, String> {
        let mut items: BTreeMap<SymbolId, PublishedItem> = BTreeMap::new();
        for ty in addressed.every().chain(addressed.cells()) {
            let named = ty.named_items().map_err(|unmapped| {
                format!(
                    "rydshift: a type whose places are kept holds what another build has no name for: {unmapped:?}"
                )
            })?;
            for item in named {
                if let Entry::Vacant(slot) = items.entry(item) {
                    slot.insert(name(item)?);
                }
            }
        }
        Ok(PublishedAddressed {
            addressed: addressed.clone(),
            items: items.into_iter().collect(),
        })
    }

    /// Whether the translation keeps the places of no type's references.
    pub fn is_empty(&self) -> bool {
        self.addressed.is_empty()
    }

    /// Each item its types name.
    pub fn items(&self) -> impl Iterator<Item = &PublishedItem> {
        self.items.iter().map(|(_, item)| item)
    }

    /// The set as the importing build numbers its items, `find` giving its id of each.
    pub fn translated(
        &self,
        find: &dyn Fn(&PublishedItem) -> Option<SymbolId>,
    ) -> Result<Addressed, String> {
        let mut ids: BTreeMap<SymbolId, SymbolId> = BTreeMap::new();
        for (published, item) in &self.items {
            let found = find(item).ok_or_else(|| {
                format!(
                    "rydshift: the published translation of `{}` keeps the places of references to a type naming `{}`, which this build of the crate does not have",
                    item.crate_name, item.path.0
                )
            })?;
            ids.insert(*published, found);
        }
        self.addressed
            .rekeyed(&|item| ids.get(&item).copied())
            .map_err(|unmapped| {
                format!(
                    "rydshift: a type whose places a registry entry keeps holds what this build has no name for: {unmapped:?}"
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{PublishedAddressed, PublishedItem};
    use crate::link::ItemPath;
    use crate::places::Addressed;
    use crate::symbol::{CrateKey, SymbolId};
    use crate::types::{Type, Tys};

    fn item(krate: u64, index: usize) -> SymbolId {
        SymbolId {
            krate: CrateKey(krate),
            index,
        }
    }

    fn adt(of: SymbolId) -> Type {
        Type::Adt(of, Tys::empty(), Box::default())
    }

    fn named(of: SymbolId) -> Result<PublishedItem, String> {
        Ok(PublishedItem {
            crate_name: format!("crate{}", of.krate.0),
            path: ItemPath(format!("::item{}", of.index)),
        })
    }

    #[test]
    fn a_set_reads_back_as_the_importing_build_numbers_its_items() {
        let mut published = Addressed::default();
        if let Some(grown) = published.grown(vec![adt(item(1, 7))], vec![Type::Bool]) {
            published = grown;
        }
        let carried = PublishedAddressed::of(&published, &mut named);
        let text = carried
            .as_ref()
            .map_err(String::clone)
            .and_then(|carried| serde_json::to_string(carried).map_err(|error| error.to_string()));
        let read: Result<PublishedAddressed, String> =
            text.and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()));
        let imported = read.and_then(|read| {
            read.translated(&|item| {
                let wanted = item.crate_name == "crate1" && item.path.0 == "::item7";
                wanted.then_some(item_of_import())
            })
        });
        let mut expected = Addressed::default();
        if let Some(grown) = expected.grown(vec![adt(item_of_import())], vec![Type::Bool]) {
            expected = grown;
        }
        assert_eq!(imported, Ok(expected));
    }

    fn item_of_import() -> SymbolId {
        item(5, 2)
    }

    #[test]
    fn an_item_the_importing_build_lacks_is_said() {
        let mut published = Addressed::default();
        if let Some(grown) = published.grown(vec![adt(item(1, 7))], Vec::new()) {
            published = grown;
        }
        let imported = PublishedAddressed::of(&published, &mut named)
            .and_then(|carried| carried.translated(&|_| None));
        assert!(imported.is_err());
    }
}

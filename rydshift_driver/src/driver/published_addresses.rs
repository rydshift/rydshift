//! What a published translation's functions keep of shared references as the places they were
//! made of (`places::PublishedAddressed`): made in the session that packages the library, for its
//! registry entry, and kept, as this build numbers the items its types name, in the session that
//! analyses the library where a build imports it, for the crates that link it to hand its
//! functions what they take. Each item is named by its `ItemPath`, which the session reads off the
//! item's key in the IR of its crate the build keeps in `links`.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rustc_data_structures::fingerprint::Fingerprint;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefPathHash;
use rydshift_ir::link::{
    ItemKey, ItemPath, LibraryRef, read_addressed, read_library, write_addressed,
};
use rydshift_ir::places::{PublishedAddressed, PublishedItem};
use rydshift_ir::symbol::{CrateKey, SymbolId};

/// The path of the item `key` stands for, from its crate's root: `None` where the session has no
/// such item.
fn item_path(tcx: TyCtxt<'_>, key: ItemKey) -> Option<ItemPath> {
    let ItemKey(first, second) = key;
    let def_id = tcx.def_path_hash_to_def_id(DefPathHash(Fingerprint::new(first, second)))?;
    Some(ItemPath(tcx.def_path(def_id).to_string_no_crate_verbose()))
}

/// What the library `key` the session packages keeps, as the back end `back_end` generated it, with
/// each item its types name as every build of its crate knows it.
pub(super) fn published_of(
    tcx: TyCtxt<'_>,
    links: &Path,
    key: CrateKey,
    back_end: &str,
) -> Result<PublishedAddressed, String> {
    let addressed = read_addressed(links, key, back_end)?;
    let mut libraries: BTreeMap<CrateKey, (String, Vec<(ItemKey, SymbolId)>)> = BTreeMap::new();
    PublishedAddressed::of(&addressed, &mut |item| {
        let (crate_name, keys) = match libraries.entry(item.krate) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(unread) => {
                let library = read_library(links, item.krate)?.ok_or_else(|| {
                    format!(
                        "rydshift: the package keeps the places of references to a type naming an item of a crate whose IR the build did not keep: {item:?}"
                    )
                })?;
                unread.insert((library.name, library.keys))
            }
        };
        keys.iter()
            .find(|(_, symbol)| *symbol == item)
            .and_then(|(key, _)| item_path(tcx, *key))
            .map(|path| PublishedItem {
                crate_name: crate_name.clone(),
                path,
            })
            .ok_or_else(|| {
                format!(
                    "rydshift: the package keeps the places of references to a type naming an item of `{crate_name}` the session cannot name: {item:?}"
                )
            })
    })
}

/// Keeps `published`, what the registry entry of the published translation of `library`, the
/// crate the session analyses, says its functions keep of shared references, in `links` as this
/// build numbers the items its types name, where the crates that link it read it as the back end
/// `back_end` generates them.
pub(super) fn keep_imported(
    tcx: TyCtxt<'_>,
    links: &Path,
    library: &LibraryRef<'_>,
    back_end: &str,
    published: &PublishedAddressed,
) -> Result<(), String> {
    let wanted: BTreeSet<&PublishedItem> = published.items().collect();
    let crates: BTreeSet<&str> = wanted.iter().map(|item| item.crate_name.as_str()).collect();
    // Two crates of one name may have an item of one path: such an item is named by neither.
    let mut found: BTreeMap<PublishedItem, Option<SymbolId>> = BTreeMap::new();
    let mut note = |crate_name: &str, keys: &[(ItemKey, SymbolId)]| {
        if !crates.contains(crate_name) {
            return;
        }
        for (key, symbol) in keys {
            let Some(path) = item_path(tcx, *key) else {
                continue;
            };
            let item = PublishedItem {
                crate_name: crate_name.to_owned(),
                path,
            };
            if !wanted.contains(&item) {
                continue;
            }
            found
                .entry(item)
                .and_modify(|known| {
                    if *known != Some(*symbol) {
                        *known = None;
                    }
                })
                .or_insert(Some(*symbol));
        }
    };
    note(library.name, library.keys);
    for linked in &library.links {
        if let Some(linked_library) = read_library(links, *linked)? {
            note(&linked_library.name, &linked_library.keys);
        }
    }
    let translated = published.translated(&|item| found.get(item).copied().flatten())?;
    write_addressed(links, library.key, back_end, &translated)
}

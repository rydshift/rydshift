//! The published translations a program generates from their source instead of importing: those
//! that hold references as values where no conversion reaches them and the program keeps their
//! places (`places::unconverted`), and those that link one, as a program has one copy of a crate.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rydshift_ir::Origin;
use rydshift_ir::link::{read_addressed, read_library};
use rydshift_ir::places::{Addressed, unconverted};
use rydshift_ir::symbol::CrateKey;

use crate::driver::dependencies::crates::not_kept;

/// What names a crate of a build for the sessions that compile it: its name and its version.
pub(in crate::driver) fn named(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}

/// A crate the program links, as it is read here.
struct Linked {
    /// What names it, where it is a published translation.
    published: Option<String>,
    links: Vec<CrateKey>,
    sourced: bool,
}

/// Those of the crates kept in `links` that `roots` link, themselves or through others, where the
/// program addresses `program`, as the back end `back_end` generates it.
pub(super) fn sourced(
    links: &Path,
    back_end: &str,
    roots: impl IntoIterator<Item = CrateKey>,
    program: &Addressed,
) -> Result<BTreeSet<String>, String> {
    if program.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut crates: BTreeMap<CrateKey, Linked> = BTreeMap::new();
    let mut pending: Vec<CrateKey> = roots.into_iter().collect();
    while let Some(key) = pending.pop() {
        if crates.contains_key(&key) {
            continue;
        }
        let library = read_library(links, key)?.ok_or_else(|| not_kept(key))?;
        let linked = library.links.clone();
        pending.extend(&linked);
        let published = match &library.origin {
            Origin::Published(release) => Some(named(&library.name, &release.version)),
            Origin::Package { .. } | Origin::Dependency { .. } => None,
        };
        let sourced = if published.is_some() {
            let kept = read_addressed(links, key, back_end)?;
            unconverted(library.into_linked()?.linked.items.load()?, &kept, program)
        } else {
            false
        };
        crates.insert(
            key,
            Linked {
                published,
                links: linked,
                sourced,
            },
        );
    }
    loop {
        let more: Vec<CrateKey> = crates
            .iter()
            .filter(|(_, linked)| {
                !linked.sourced
                    && linked
                        .links
                        .iter()
                        .any(|key| crates.get(key).is_some_and(|other| other.sourced))
            })
            .map(|(key, _)| *key)
            .collect();
        if more.is_empty() {
            break;
        }
        for key in more {
            if let Some(linked) = crates.get_mut(&key) {
                linked.sourced = true;
            }
        }
    }
    Ok(crates
        .into_values()
        .filter(|linked| linked.sourced)
        .filter_map(|linked| linked.published)
        .collect())
}

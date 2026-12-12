//! How what is written into a crate reaches another crate: through a name at the crate's root,
//! which the crate declares for each crate the written code names. A path from the root, or an
//! import, reaches a crate the root does not declare only from edition 2018, and a bare path
//! reaches whatever item of the module is named like the crate; a `crate::` path reaches the
//! declared name at every edition, and nothing of the crate's own shadows it.

use std::collections::BTreeSet;

/// What the name at the root of a crate written into starts with, before the crate it names.
const EXTERN: &str = "__rydshift_extern_";

/// The crates every crate written into reaches: the support and the codec name the standard
/// library through them.
const STANDARD: [&str; 2] = ["core", "std"];

/// The path the crate `krate` is reached by from code written into another crate.
pub fn extern_root(krate: &str) -> String {
    format!("crate::{EXTERN}{krate}")
}

/// `path`, an item of another crate as rustc prints it, starting with that crate's name, as code
/// written into a crate names it.
pub fn rooted(path: &str) -> String {
    format!("crate::{EXTERN}{path}")
}

/// The crate the path `written`, as `rooted` writes one, starts in.
pub fn extern_crate_of(written: &str) -> Option<&str> {
    let rest = written.strip_prefix("crate::")?.strip_prefix(EXTERN)?;
    let end = rest
        .find(|character: char| !(character.is_alphanumeric() || character == '_'))
        .unwrap_or(rest.len());
    rest.get(..end).filter(|krate| !krate.is_empty())
}

/// The crates the code `written` reaches, the standard library's always.
pub fn reached_crates<'source>(
    written: impl IntoIterator<Item = &'source str>,
) -> BTreeSet<&'source str> {
    let marker = format!("crate::{EXTERN}");
    let mut crates: BTreeSet<&str> = STANDARD.into_iter().collect();
    for source in written {
        let mut rest = source;
        while let Some(at) = rest.find(&marker) {
            let from = rest.get(at..).unwrap_or_default();
            crates.extend(extern_crate_of(from));
            rest = from.get(marker.len()..).unwrap_or_default();
        }
    }
    crates
}

/// The names to declare at the root of a crate `written` is written into: one for each crate the
/// written code reaches.
pub fn standard_names<'source>(written: impl IntoIterator<Item = &'source str>) -> String {
    reached_crates(written)
        .into_iter()
        .map(|krate| format!("#[doc(hidden)] extern crate {krate} as {EXTERN}{krate};"))
        .collect::<Vec<_>>()
        .join(" ")
}

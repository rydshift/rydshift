//! The names the island values of a crate are written by, in the program's analysis and in the
//! island alike (`docs/whitepaper/generic-islands.md`).

use std::collections::{BTreeMap, BTreeSet};

/// The program's code of a crate's island values, by the family it is of, and the unstable
/// features of the standard library it uses, which the crate is analysed with.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct Families {
    pub code: BTreeMap<String, String>,
    pub features: BTreeSet<String>,
}

/// The island's module of a crate's island values, and the unstable features of the standard
/// library it uses, which the island compiles the crate with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IslandModule {
    pub source: String,
    pub features: BTreeSet<String>,
}

/// The module the island values are written in, at the crate's root.
pub const MODULE: &str = "__rydshift_island_values";

/// The island function that drops what the island holds of an island value the program let go
/// of.
pub const RELEASE: &str = "__rydshift_island_value_release";

/// The name the module of island values gives the `alloc` crate, which a crate without `std`
/// reaches its boxes by.
pub const ALLOC: &str = "__rydshift_alloc";

/// The island's table of the functions of a type, for the island value called `name`.
pub fn table(name: &str) -> String {
    format!("{name}Table")
}

/// The island's table of the functions of a type, for the island value called `name`, as code
/// anywhere in the crate names it.
pub fn table_path(name: &str) -> String {
    format!("crate::{MODULE}::{}", table(name))
}

/// The module of island values the program's crate is analysed with, written at the end of its
/// root: the release function, and the program's code of each family.
pub fn program_module(families: &Families) -> String {
    let mut text = format!(
        "\n#[doc(hidden)] pub mod {MODULE} {{ extern crate alloc as {ALLOC}; #[doc(hidden)] pub fn {RELEASE}(entry: u64) {{ let _ = (entry,); crate::__rydshift_extern_core::unreachable!() }} "
    );
    // Each item on a line of its own, as a diagnostic shows the whole line it points into.
    for family in families.code.values() {
        text.push('\n');
        text.push_str(family);
    }
    text.push_str("}\n");
    text
}

/// The island's half of the byte codec, as code anywhere in the crate names it.
pub fn wire_path() -> String {
    format!("crate::{}", super::WIRE_MODULE)
}

/// What the island's exports stand on, as code anywhere in the crate names it.
pub fn support_path() -> String {
    format!("crate::{}", super::SUPPORT_MODULE)
}

//! What tells a constant built of parts or computed apart from every other, which a type that
//! carries one is compared and hashed by in place of the expression that makes it.

use crate::generics::GenericArgument;
use crate::link::ItemPath;
use crate::symbol::SymbolId;

/// A constant built of parts (`ConstArgument::Built`) or a computed array length.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum ConstKey {
    /// A value rustc evaluated, as rustc spells it: a value names no item of the build by id.
    Spelled(String),
    /// A constant computed in a body of its own.
    Computed(ComputedKey),
}

/// A constant generic code computes, as `{ dbl(N) }` is under `generic_const_exprs`: the body it is
/// computed in and the arguments that body's item is at. rustc writes such a constant as its
/// source, which another item may repeat, so its source does not tell it apart.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct ComputedKey {
    /// The nearest item the body is nested in.
    pub item: SymbolId,
    /// The body's path from its crate's root, which tells apart the constants of one item.
    pub path: ItemPath,
    /// What each generic parameter of the body is given, in order: none for a lifetime.
    pub given: Vec<Option<GenericArgument>>,
}

//! What classification learns about a crate before any of it is resolved.

use std::collections::BTreeMap;

use crate::ir::need::NeedSite;
use crate::ir::symbol::{ModuleId, SymbolId};

/// What a need is charged to: the item it is in, or the module for something that is not an
/// item of the IR.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Owner {
    Item(SymbolId),
    Module(ModuleId),
}

/// An item that does something an output language may have no exact form for, and where.
#[derive(Debug)]
pub struct ItemNeeds {
    pub owner: Owner,
    /// The module the owner is in.
    pub module: ModuleId,
    pub sites: Vec<NeedSite>,
}

/// What is known of a crate's items before any is resolved.
#[derive(Default, Debug)]
pub struct Classification {
    /// Every item that has a need.
    pub needs: Vec<ItemNeeds>,
    /// For each item written inside the body of another, that other item. Nothing outside
    /// the body can name such an item, so whatever it needs, the item around it needs too.
    pub enclosing: BTreeMap<SymbolId, SymbolId>,
}

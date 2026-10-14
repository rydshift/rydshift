//! What classification learns about a crate before any of it is resolved.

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

/// Every such item of a crate.
#[derive(Default, Debug)]
pub struct Classification {
    pub needs: Vec<ItemNeeds>,
}

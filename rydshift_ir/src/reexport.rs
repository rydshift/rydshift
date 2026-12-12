//! What a module of the crate gives under a path of its own that another module declares, as
//! `pub use` writes it.

use crate::symbol::{ModuleId, SpanId, SymbolId};

/// What a module re-exports.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Reexports {
    /// Each item, under the name the module gives it.
    Items(Vec<Reexport>),
    /// Everything another module gives: the module is another path of it, and declares nothing.
    Whole(ModuleId),
}

impl Default for Reexports {
    fn default() -> Self {
        Reexports::Items(Vec::new())
    }
}

/// An item a module re-exports: a type, a trait, a function or a constant, of another module of
/// the crate or of a crate it links.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Reexport {
    /// The name the module gives it.
    pub name: String,
    pub item: SymbolId,
    /// The public functions and constants of a type's own impls, which whoever names the type
    /// reaches through it.
    pub members: Vec<SymbolId>,
    /// The `pub use` that gives it.
    pub span: SpanId,
}

impl Reexports {
    pub fn items(&self) -> &[Reexport] {
        match self {
            Reexports::Items(items) => items,
            Reexports::Whole(_) => &[],
        }
    }

    /// The module this one is another path of.
    pub fn whole(&self) -> Option<ModuleId> {
        match self {
            Reexports::Items(_) => None,
            Reexports::Whole(module) => Some(*module),
        }
    }

    /// Every item the re-exports name, which the crate reaches as one its own code names.
    pub fn symbols(&self) -> impl Iterator<Item = SymbolId> + '_ {
        self.items().iter().flat_map(|reexport| {
            std::iter::once(reexport.item).chain(reexport.members.iter().copied())
        })
    }
}

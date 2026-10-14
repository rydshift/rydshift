//! The identities the IR refers to things by, and the table that names them.

/// A module of the crate.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct ModuleId(pub usize);

/// An item of the crate: a function, a type, a trait, an impl.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct SymbolId(pub usize);

/// A local variable or parameter of one body.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct LocalId(pub usize);

/// What a `break` or a `continue` of one body leaves: a loop, or a labelled block.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct TargetId(pub usize);

/// A scope within one body at whose end temporaries are dropped.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug,
)]
pub struct ScopeId(pub usize);

/// A position in the source, opaque to back ends: they hand it back when reporting an error.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpanId(pub usize);

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Symbol {
    /// The item's Rust name, as written.
    pub name: String,
    pub module: ModuleId,
    pub span: SpanId,
}

/// Every item of the crate, by `SymbolId`.
#[derive(serde::Serialize, serde::Deserialize, Default, Debug)]
pub struct SymbolTable {
    symbols: Vec<Symbol>,
}

impl SymbolTable {
    pub fn add(&mut self, symbol: Symbol) -> SymbolId {
        self.symbols.push(symbol);
        SymbolId(self.symbols.len().saturating_sub(1))
    }

    pub fn get(&self, id: SymbolId) -> Option<&Symbol> {
        self.symbols.get(id.0)
    }
}

//! Algebraic data types declared by the crate.

use super::symbol::SymbolId;
use super::types::Type;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdtKind {
    Struct,
    Enum,
}

#[derive(Debug)]
pub struct Adt {
    pub symbol: SymbolId,
    /// The user `Drop::drop` method, when the type declares one.
    pub destructor: Option<SymbolId>,
    pub generics: super::generics::Generics,
    pub kind: AdtKind,
    pub variants: Vec<Variant>,
    /// Whether code outside this crate can name the type.
    pub reachable: bool,
}

#[derive(Debug)]
pub struct Variant {
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(Debug)]
pub struct Field {
    /// `None` for tuple fields, whose position is their Rust name.
    pub name: Option<String>,
    pub ty: Type,
}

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

impl Adt {
    /// Whether the type is an enum none of whose variants holds anything: a value of it is
    /// which variant it is and no more.
    pub fn is_fieldless_enum(&self) -> bool {
        self.kind == AdtKind::Enum
            && self
                .variants
                .iter()
                .all(|variant| variant.fields.is_empty())
    }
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

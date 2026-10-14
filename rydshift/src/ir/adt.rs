//! Algebraic data types declared by the crate.

use super::symbol::SymbolId;
use super::types::Type;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdtKind {
    Struct,
    Enum,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Adt {
    pub symbol: SymbolId,
    /// The user `Drop::drop` method, when the type declares one.
    pub destructor: Option<SymbolId>,
    pub generics: super::generics::Generics,
    pub representation: Representation,
    /// Whether code outside this crate can name the type.
    pub reachable: bool,
}

/// What generated code knows of a type's values.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub enum Representation {
    /// Generated code builds its values and reads them, field by field.
    Fields(Fields),
    /// Its values stay in an island, and generated code holds each by a handle.
    Opaque(Opaque),
}

/// A struct or an enum as generated code builds it.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Fields {
    pub kind: AdtKind,
    pub variants: Vec<Variant>,
}

/// A type whose values stay in an island.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Opaque {
    /// The export of the island that drops a value generated code lets go of. A type no
    /// island function gives a value of has none, and generated code never holds one.
    pub drop: Option<String>,
}

impl Fields {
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

impl Adt {
    /// The type's fields, when generated code builds its values.
    pub fn fields(&self) -> Option<&Fields> {
        match &self.representation {
            Representation::Fields(fields) => Some(fields),
            Representation::Opaque(_) => None,
        }
    }

    /// Whether the type is an enum none of whose variants holds anything.
    pub fn is_fieldless_enum(&self) -> bool {
        self.fields().is_some_and(Fields::is_fieldless_enum)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Variant {
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Field {
    /// `None` for tuple fields, whose position is their Rust name.
    pub name: Option<String>,
    pub ty: Type,
}

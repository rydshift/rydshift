//! How generic code composes a layout of the layouts it is handed (`ArgumentLayout::Composed`):
//! a type built of type parameters and projections, which only its callers know, is laid out of
//! theirs as rustc lays out the same parts. What it is handed is the layout of each of those
//! atoms alone, so what an item needs stays finite whatever types reach it.

use super::ArgumentLayout;

/// What composing reads of a type's layout beside its size: its alignment, its largest niche and
/// whether it has a value. A primitive's, or a type's rustc lays out whatever its parameters.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct MemoryLayout {
    pub size: u64,
    pub align: u64,
    pub niche: Option<LayoutNiche>,
    pub uninhabited: bool,
}

/// A scalar's values that are no value of its type, which an enum around it may tag itself
/// with: rustc's `Niche`, the valid values `start..=end`, wrapping within `bytes` bytes, at
/// `offset`.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct LayoutNiche {
    pub offset: u64,
    pub bytes: u8,
    pub start: u128,
    pub end: u128,
}

/// A layout composed of parts: what rustc lays out of the same.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum LayoutRecipe {
    /// A layout the item knows or is handed: `Known`, `Need` or `Requirement`.
    Part(ArgumentLayout),
    /// A type whose layout rustc lays out whatever its parameters, as `Vec<T>`'s, whose `Copy`,
    /// `Freeze`, drop glue and name are still theirs.
    Laid {
        memory: MemoryLayout,
        copy: LayoutFlag,
        freeze: LayoutFlag,
        drop_free: LayoutFlag,
        name: Vec<NamePiece>,
    },
    /// A tuple of these, whose last may be unsized: `Copy`, `Freeze` and free of drop glue where
    /// each is, named as rustc names a tuple.
    Tuple(Vec<LayoutRecipe>),
    /// `[element; count]`: `Copy` and `Freeze` where its element is, and free of drop glue where
    /// it is or `count` is zero.
    Array {
        element: Box<LayoutRecipe>,
        count: u64,
    },
    /// A struct, an enum or a closure of these.
    Aggregate(Box<Aggregate>),
}

/// A struct, an enum or what a closure captures, laid out of its fields.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Aggregate {
    pub kind: AggregateKind,
    /// Each variant's fields: a struct's one.
    pub variants: Vec<Vec<LayoutRecipe>>,
    /// Each variant's discriminant, as its integer holds it: none of a struct.
    pub discriminants: Vec<u128>,
    pub repr: AggregateRepr,
    /// Whether it is `UnsafeCell`, which may change behind a shared reference: it hides its
    /// field's niche and is never `Freeze`.
    pub hides_niche: bool,
    pub copy: LayoutFlag,
    pub freeze: LayoutFlag,
    pub drop_free: LayoutFlag,
    pub name: Vec<NamePiece>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AggregateKind {
    /// A struct or a closure: whether its last field's type may be unsized, which keeps it last.
    Struct {
        maybe_unsized: bool,
    },
    Enum,
}

/// A type's `#[repr]`, as far as its layout follows from it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AggregateRepr {
    pub repr_c: bool,
    /// The integer of an enum's discriminant a `repr` names.
    pub int: Option<ReprInteger>,
    pub pack: Option<u64>,
    pub align: Option<u64>,
}

/// The integer a `repr` names for an enum's discriminant, and whether it is signed.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ReprInteger {
    pub width: IntegerWidth,
    pub signed: bool,
}

/// An integer's width: rustc's `Integer`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IntegerWidth {
    I8,
    I16,
    I32,
    I64,
    I128,
}

/// Whether a composed type is `Copy`, `Freeze`, or free of drop glue: always, never, or where each
/// part named is.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum LayoutFlag {
    Always,
    Never,
    WhereEach(Vec<LayoutRecipe>),
}

/// A piece of a composed type's name as rustc writes it: text, or a part's name.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum NamePiece {
    Text(String),
    Part(LayoutRecipe),
}

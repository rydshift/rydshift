//! The runtime's impls of the lending traits for the standard library's collections that say where
//! what they lend lies, by how what the collection holds is laid out (`ops/PlacedIndex.swift`,
//! `borrow/PlacedViews.swift`).

/// A witness of a collection's impl beside a layout.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PlacedName {
    Index,
    IndexMut,
    DequeIndex,
    DequeIndexMut,
    HashMapIndex,
    BTreeMapIndex,
    /// An `Index` of a map whose key is handed as the place it lies in, or as a slice's.
    IndexByPlace,
    IndexByRow,
    Row,
    RowMut,
    /// How what a collection holds lies, as a type, and the runtime's of the layouts code is handed.
    LaidKind,
    LaidElement,
    LaidEntry,
    LaidNode,
    LaidSecondVariant,
    LaidSecondField,
    Lazy,
    LazyMut,
    /// A `Cow` whose borrow keeps where that lies.
    Cow,
    CowRow,
    /// One of a slice as generic code that keeps where what its `Cow` borrows lies holds it.
    CowLentRow,
    HeldOwning,
    /// What drops a `Cow` whatever holds its borrow.
    CowGlue,
    FromHeldCow,
    IntoHeldCow,
}

impl PlacedName {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            PlacedName::Index => "PlacedIndex",
            PlacedName::IndexMut => "PlacedIndexMut",
            PlacedName::DequeIndex => "PlacedDequeIndex",
            PlacedName::DequeIndexMut => "PlacedDequeIndexMut",
            PlacedName::HashMapIndex => "PlacedHashMapIndex",
            PlacedName::BTreeMapIndex => "PlacedBTreeMapIndex",
            PlacedName::IndexByPlace => "IndexByPlace",
            PlacedName::IndexByRow => "IndexByRow",
            PlacedName::Row => "PlacedRow",
            PlacedName::RowMut => "PlacedRowMut",
            PlacedName::LaidKind => "LaidKind",
            PlacedName::LaidElement => "LaidElement",
            PlacedName::LaidEntry => "LaidEntry",
            PlacedName::LaidNode => "LaidNode",
            PlacedName::LaidSecondVariant => "LaidSecondVariant",
            PlacedName::LaidSecondField => "LaidSecondField",
            PlacedName::Lazy => "PlacedLazy",
            PlacedName::LazyMut => "PlacedLazyMut",
            PlacedName::Cow => "PlacedCow",
            PlacedName::CowRow => "PlacedCowRow",
            PlacedName::CowLentRow => "PlacedCowLentRow",
            PlacedName::HeldOwning => "HeldOwning",
            PlacedName::CowGlue => "CowGlue",
            PlacedName::FromHeldCow => "FromHeldCow",
            PlacedName::IntoHeldCow => "IntoHeldCow",
        }
    }
}

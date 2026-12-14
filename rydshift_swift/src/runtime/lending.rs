//! The runtime's witnesses of what lends a `&mut`, and the place generic code holds what one
//! lends as (`borrow/LentObjects.swift`, `borrow/GenericPlaces.swift`, `borrow/Views.swift`,
//! `iter/LentIterator.swift`).

/// A declaration of the runtime's of what is lent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LendingName {
    Exchanged,
    Held,
    Iter,
    Place,
    Through,
    /// The `MutRef` generic code holds what a bound's witness lends as.
    GenericPlaces,
    /// What an impl lends as a `MutRef`, as the code that names its type holds it.
    ObjectLent,
    SliceLent,
    IndexedObjectLent,
    IndexedSliceLent,
    /// `impl Iterator for &mut I` where the `&mut` is the object it borrows, and the two beside it.
    Iterator,
    DoubleEndedIterator,
    ExactSizeIterator,
}

impl LendingName {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Exchanged => "LentExchanged",
            Self::Held => "LentHeld",
            Self::Iter => "LentIter",
            Self::Place => "LentPlace",
            Self::Through => "LentThrough",
            Self::GenericPlaces => "GenericPlaces",
            Self::ObjectLent => "ObjectLent",
            Self::SliceLent => "SliceLent",
            Self::IndexedObjectLent => "IndexedObjectLent",
            Self::IndexedSliceLent => "IndexedSliceLent",
            Self::Iterator => "LentIterator",
            Self::DoubleEndedIterator => "LentDoubleEndedIterator",
            Self::ExactSizeIterator => "LentExactSizeIterator",
        }
    }
}

//! The runtime's impls of the standard library's traits for a trait object of the program's,
//! through the runtime's object of each supertrait it has of them (`lang/ObjectViews.swift`,
//! `io/ObjectViewedWriters.swift`, `iter/IteratingObject.swift`), and for the view of an
//! iterator generic code is handed crossed, through the iterator it crosses
//! (`iter/CrossedWitnesses.swift`, `iter/CrossedViews.swift`).

/// A declaration of the runtime's object views.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Viewed {
    ObjectView,
    IteratorObjectView,
    IteratingObject,
    BackIteratingObject,
    ExactIteratingObject,
    Octal,
    LowerHex,
    UpperHex,
    Binary,
    LowerExp,
    UpperExp,
    Pointer,
    PartialEq,
    PartialOrd,
    AsRef,
    Borrow,
    AsMut,
    BorrowMut,
    Deref,
    DerefMut,
    ToString,
    Hasher,
    IoWrite,
    IoRead,
    IoBufRead,
    IoSeek,
    FmtWrite,
    CrossedClone,
    CrossedDebug,
    CrossedDefault,
    CrossedViews,
}

impl Viewed {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::ObjectView => "ObjectView",
            Self::IteratorObjectView => "IteratorObjectView",
            Self::IteratingObject => "IteratingObject",
            Self::BackIteratingObject => "BackIteratingObject",
            Self::ExactIteratingObject => "ExactIteratingObject",
            Self::Octal => "ViewedOctal",
            Self::LowerHex => "ViewedLowerHex",
            Self::UpperHex => "ViewedUpperHex",
            Self::Binary => "ViewedBinary",
            Self::LowerExp => "ViewedLowerExp",
            Self::UpperExp => "ViewedUpperExp",
            Self::Pointer => "ViewedPointer",
            Self::PartialEq => "ViewedPartialEq",
            Self::PartialOrd => "ViewedPartialOrd",
            Self::AsRef => "ViewedAsRef",
            Self::Borrow => "ViewedBorrow",
            Self::AsMut => "ViewedAsMut",
            Self::BorrowMut => "ViewedBorrowMut",
            Self::Deref => "ViewedDeref",
            Self::DerefMut => "ViewedDerefMut",
            Self::ToString => "ViewedToString",
            Self::Hasher => "ViewedHasher",
            Self::IoWrite => "ViewedIoWrite",
            Self::IoRead => "ViewedIoRead",
            Self::IoBufRead => "ViewedIoBufRead",
            Self::IoSeek => "ViewedIoSeek",
            Self::FmtWrite => "ViewedFmtWrite",
            Self::CrossedClone => "CrossedClone",
            Self::CrossedDebug => "CrossedDebug",
            Self::CrossedDefault => "CrossedDefault",
            Self::CrossedViews => "CrossedViews",
        }
    }
}

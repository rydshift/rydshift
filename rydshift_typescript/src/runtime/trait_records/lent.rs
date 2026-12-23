//! The members by which a record of a lending trait says where what it lends lies, beside those
//! that give it (`ptr/lent.ts`).

use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;

/// A member that gives the `Ref` of the part an impl lends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LentMember {
    AsRef,
    Borrow,
    Deref,
    Index,
}

impl LentMember {
    /// The member of a record of `lending`, where that lends a part of its receiver.
    pub fn of(lending: StdTrait) -> Option<Self> {
        if lending == StdTrait::Index {
            Some(Self::Index)
        } else if lending == StdTrait::Deref {
            Some(Self::Deref)
        } else if lending == StdTrait::View(ViewTrait::AsRef) {
            Some(Self::AsRef)
        } else if lending == StdTrait::View(ViewTrait::Borrow) {
            Some(Self::Borrow)
        } else {
            None
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AsRef => "asRefLent",
            Self::Borrow => "borrowLent",
            Self::Deref => "derefLent",
            Self::Index => "indexLent",
        }
    }
}

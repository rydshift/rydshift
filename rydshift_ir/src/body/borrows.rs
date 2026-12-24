//! Where what the borrows and the patterns of a body refer to lies.

use crate::symbol::{LocalId, SpanId};

/// A borrow at `span` rustc promotes to a constant of its own, of `size` bytes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct PromotedBorrow {
    pub span: SpanId,
    pub size: u64,
}

/// Where the place a borrow at `span` is of lies, `within` what it is a part of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlacedBorrow {
    pub span: SpanId,
    pub within: crate::coercion::PlaceWithin,
}

/// The part of what a pattern matches that it binds to `local` by reference, which lies `within`
/// what is matched is a part of, or, `referred`, what it refers to: that itself, or the `element`
/// of the slice it is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoundPart {
    pub local: LocalId,
    pub referred: bool,
    /// Whether the reference is one the pattern goes through inside what is matched, or the item
    /// or parameter the pattern takes apart: the innermost it goes through to the part.
    pub nested: bool,
    pub element: Option<BoundElement>,
    pub within: BoundWithin,
}

/// How the part a pattern binds lies in what it is measured from.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoundWithin {
    Laid(crate::coercion::PlaceWithin),
    /// By the layouts its item is handed for the binding at this span (`Body::handed_within`),
    /// where the types are generic.
    Handed(SpanId),
}

impl BoundWithin {
    /// The size of what the part is measured from, where rustc lays that out.
    pub fn laid_size(self) -> Option<u64> {
        match self {
            Self::Laid(within) => Some(within.size),
            Self::Handed(_) => None,
        }
    }
}

/// An element of a slice a pattern matches, aligned at `align`, where rustc lays it out: the one
/// at `index`, or `index` past the last back from the end. What the part it holds is measured from
/// is the element, whose size that says.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoundElement {
    pub index: u64,
    pub from_end: bool,
    pub align: Option<u64>,
}

/// What the closure parameter `local`, a shared reference to a sized value, refers to, measured
/// `within` as rustc lays it out or as the item is handed: the size of the slot a copy the standard
/// library lends the closure lies in, as Rust's lies in its adapter's.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParamReferent {
    pub local: LocalId,
    pub within: BoundWithin,
}

/// What the parameter at `position` of the function of the program's made a value at `span`, a
/// shared reference to the sized `referent` where the value is made, refers to, measured `within`
/// as rustc lays it out or as the item is handed: the size of the slot a copy the standard library
/// lends the function lies in.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct ValueReferent {
    pub span: SpanId,
    pub position: usize,
    pub referent: crate::types::Type,
    pub within: BoundWithin,
}

/// A borrow at `span` of a part of a place whose type is generic, which lies `within` it as the
/// layouts its item is handed say.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct HandedBorrow {
    pub span: SpanId,
    pub within: crate::coercion::HandedWithin,
}

/// A borrow at `span` of a whole array of `size` bytes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct BorrowedArray {
    pub span: SpanId,
    pub size: u64,
}

//! Where the parts of what a call lends an island lie, as the program's target lays them out: a
//! shared reference the island gives back into a value it was lent says which part it is to by the
//! path of parts down to it (`rydshift_island`'s `wire/lent_values.rs`), and lies in the program at
//! the value's place and the offset of each part on the way, which the island's own layout, another
//! target's, does not say.

use crate::body::ElementLayout;
use crate::types::Type;

/// A type of the values an export is lent, or of a part of one, with where its parts lie.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct LentLayout {
    pub ty: Type,
    pub parts: LentParts,
}

/// The parts of a type, each by its position among those the island visits of it, in the order they
/// cross.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum LentParts {
    /// The fields of a struct or a tuple.
    Fields(Vec<LentPart>),
    /// The fields of each variant of an enum, by the variant's name.
    Variants(Vec<(String, Vec<LentPart>)>),
    /// Elements of `size` bytes each at `align`, one after another: where an array lies, or in the
    /// allocation of a vector or a boxed slice, or where a slice starts.
    Elements {
        element: Type,
        size: u64,
        align: u64,
        kept: ElementsKept,
    },
    /// What a box holds, which is no part of its own on the path.
    Boxed(Type),
    /// What another collection holds, laid out as `layout`: a map's key and value, or the one type
    /// of its elements.
    Collection {
        held: Vec<Type>,
        layout: ElementLayout,
    },
}

/// Where the elements of a type lie.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ElementsKept {
    /// In the value itself, as an array's.
    Within,
    /// Where what holds them refers, as a vector's allocation and a slice's elements.
    Apart,
}

/// A part of a value: how many bytes into it, and its type.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct LentPart {
    pub offset: u64,
    pub ty: Type,
}

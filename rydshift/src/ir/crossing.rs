//! Where a standard function's own signature has an integer the program holds otherwise than
//! the runtime (`IntegerHolding::crosses`): the runtime takes and gives `isize` and `usize` as
//! numbers and the 64- and 128-bit integers as bigints, and a crate that holds them otherwise
//! converts each at the call. A value of a type parameter that happens to be one is the crate's
//! own and crosses as it is.

use super::call::StdTraitMethod;
use super::std_item::StdItem;
use super::types::IntType;

/// One step into a type, to where an integer that crosses is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CrossingStep {
    /// Through a shared reference, which is the value it borrows.
    Deref,
    /// A field of a tuple of `of` fields.
    Field { index: usize, of: usize },
    /// What `Some` holds.
    Some,
    /// What `Ok` holds.
    Ok,
    /// What `Err` holds.
    Err,
    /// An argument of a closure of `of` arguments that the runtime calls.
    Argument { index: usize, of: usize },
    /// What a closure the runtime calls gives back.
    Returned,
    /// Each item an iterator the runtime makes gives.
    Item,
    /// The bounds of a range the runtime reads.
    Range,
}

/// Where in a type an integer that crosses is, and which it is.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct IntegerSite {
    pub steps: Vec<CrossingStep>,
    pub int: IntType,
}

/// The integers of a standard function's signature that cross.
#[derive(serde::Serialize, serde::Deserialize, Clone, Default, PartialEq, Eq, Debug)]
pub struct IntegerSites {
    /// Each parameter's, by its position, the receiver first.
    pub params: Vec<Vec<IntegerSite>>,
    pub output: Vec<IntegerSite>,
    /// The parameters that take an index or a range of them, as a type the call chooses
    /// (`SliceIndex`, `RangeBounds<usize>`): what crosses is what the argument is.
    pub indices: Vec<usize>,
}

impl IntegerSites {
    pub fn is_empty(&self) -> bool {
        self.output.is_empty() && self.indices.is_empty() && self.params.iter().all(Vec::is_empty)
    }
}

/// Which way a value crosses between the crate and the runtime.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Crossing {
    /// An argument the crate hands the runtime.
    IntoRuntime,
    /// What the runtime gives back.
    OutOfRuntime,
}

impl Crossing {
    /// The other way: what a closure the runtime calls is given crosses out of it, and what
    /// the closure gives back crosses into it.
    pub const fn reversed(self) -> Crossing {
        match self {
            Crossing::IntoRuntime => Crossing::OutOfRuntime,
            Crossing::OutOfRuntime => Crossing::IntoRuntime,
        }
    }
}

/// A standard function a call reaches: one the IR names, or a method of a standard trait.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StdCallee {
    Item(StdItem),
    TraitMethod(StdTraitMethod),
}

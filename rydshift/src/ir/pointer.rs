//! Where a standard function's own signature has `isize` or `usize`. The runtime takes and gives
//! those as numbers; a crate that holds them as bigints converts each at the call, and a value
//! of a type parameter that happens to be `usize` is the crate's own and crosses as it is.

use super::call::StdTraitMethod;
use super::std_item::StdItem;

/// One step into a type, to where a pointer-sized integer is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PointerStep {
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

/// Where in a type a pointer-sized integer is, and whether it is `isize`.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct PointerSite {
    pub steps: Vec<PointerStep>,
    pub signed: bool,
}

/// The pointer-sized integers of a standard function's signature.
#[derive(serde::Serialize, serde::Deserialize, Clone, Default, PartialEq, Eq, Debug)]
pub struct PointerSites {
    /// Each parameter's, by its position, the receiver first.
    pub params: Vec<Vec<PointerSite>>,
    pub output: Vec<PointerSite>,
    /// The parameters that take an index or a range of them, as a type the call chooses
    /// (`SliceIndex`, `RangeBounds<usize>`): what crosses is what the argument is.
    pub indices: Vec<usize>,
}

impl PointerSites {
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

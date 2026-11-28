//! How a coercion changes a value's representation.

use super::call::{Proof, TraitId};
use super::layout::LayoutSite;
use super::types::Type;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum CoercionKind {
    Unsize,
    /// A function item made a function pointer. Where the pointer is the type a worker is
    /// spawned with, `worker` is what the worker module written for it decodes and encodes.
    ReifyFunctionPointer {
        worker: Option<Box<super::host::web::workers::WorkerFunction>>,
    },
    /// A closure made a function pointer, with the worker entry as `ReifyFunctionPointer`'s.
    ClosureFunctionPointer {
        worker: Option<Box<super::host::web::workers::WorkerFunction>>,
    },
    UnsafeFunctionPointer,
    /// A function pointer handed where the standard library takes a callable, which calls the
    /// function it holds: that function.
    PointerFunction,
    FunctionTraitObject {
        trait_id: super::std_item::StdTrait,
    },
    TraitObject {
        trait_id: TraitId,
        proof: Box<Proof>,
        /// The concrete value's layout, carried by the trait object for dynamic layout queries.
        layout: LayoutSite,
        /// The concrete type, when the trait object owns its value and so drops it.
        owned: Option<Type>,
        /// What a worker's message keeps to copy the object, where it may be sent to another
        /// thread and every part of its value crosses.
        copy: Option<Box<ObjectCopy>>,
    },
    TraitObjectUpcast {
        proof: Box<Proof>,
    },
    /// A value the standard library takes as `impl IntoIterator` that is not its own: made an
    /// iterator by the `into_iter` of the impl `proof` selects, with `extensions`, the proofs
    /// that what it makes is double-ended or exact-sized, which what wraps it steps it from the
    /// back and asks its length through.
    IntoIterator {
        proof: Box<Proof>,
        extensions: Vec<Proof>,
    },
    /// A value the standard library takes as `impl RangeBounds` that is no range of the
    /// runtime's, such as a pair of bounds: made one by the ends the impl `proof` selects gives.
    RangeBounds {
        proof: Box<Proof>,
    },
}

/// What a worker's message copies a trait object by: the value it was made of, which crosses as
/// itself, with what a decoded collection of it keeps (`WorkerEntry::proofs`).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ObjectCopy {
    pub proofs: Vec<Proof>,
}

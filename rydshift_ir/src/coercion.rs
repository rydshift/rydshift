//! How a coercion changes a value's representation.

use super::call::{Proof, TraitId, TypeIdentity};
use super::expression::{Destructor, Expression};
use super::layout::LayoutSite;
use super::places::Storage;
use super::symbol::CallerLocation;
use super::types::Type;

/// Where a program built with Rust's checks of undefined behavior aborts on a raw pointer read
/// as a reference while it is null, as `panic_nounwind` aborts.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct NullCheck {
    pub made: NullMade,
    pub location: CallerLocation,
}

/// Where the place a raw pointer is made of lies, as rustc lays it out: `offset` bytes into the
/// storage it is a part of through fields alone, a variable or what a reference or pointer points
/// at, which is `size` bytes. Absent where a step indexes or a type is not known whole.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaceWithin {
    pub offset: u64,
    pub size: u64,
}

/// Where a place lies within what it is a part of where their types are generic, which only the
/// layouts `site` hands say: the first is that of what the place is a part of, whose size it is,
/// and the offsets of `parts` add up to the place's.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct HandedWithin {
    pub site: LayoutSite,
    pub parts: Vec<HandedPart>,
}

/// A step from what a place is a part of toward the place.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandedPart {
    /// A step whose types are known, `offset` bytes in.
    Laid(u64),
    /// The field `field` of the variant `variant` of the type whose layout the site hands at
    /// `layout`.
    Field {
        layout: usize,
        variant: usize,
        field: usize,
    },
    /// The element `index` of an array whose element's layout the site hands at `layout`.
    Element { layout: usize, index: u64 },
}

/// What a null pointer is refused as.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum NullMade {
    /// A reference, `&*pointer`, whatever it points at: "null reference produced".
    Reference,
    /// A place read, written or moved, of a pointee not zero-sized: "null pointer dereference
    /// occurred".
    Place,
    /// A place, as `Place`, of a pointee whose size generic code learns from the layout `site`
    /// hands it, which is refused only where that size is not zero.
    SizedPlace(LayoutSite),
}

/// The vtable a trait object of a callable is made with, one for each type it is made of, as
/// rustc's: of the type the program names, or of the whole type a site hands generic code.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallableVtable {
    Named(TypeIdentity),
    Handed(LayoutSite),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum CoercionKind {
    Unsize,
    /// A reference made a raw pointer, as `&x as *const T` and `&raw const x` make one.
    ReferencePointer {
        within: Option<PlaceWithin>,
    },
    /// A value moved out of a place that raw pointers go on pointing at, which keeps the objects
    /// the place holds: the value is of objects of its own (`places::Storage`).
    Relocated(Box<Storage>),
    /// A raw pointer to a trait object, a slice or text cast `as` one to a struct that ends in
    /// it: the struct made around what the pointer points at, lying where that does. `levels` are
    /// the structs on the way, outermost first, and `elements` hands the layout of a slice's
    /// elements, where the pointer points at one.
    Wrapping {
        levels: Vec<WrappingLevel>,
        elements: Option<LayoutSite>,
    },
    /// A raw pointer read as a reference, as `*pointer` and `&*pointer` read one, which Rust's
    /// checks of undefined behavior refuse null where `check` is.
    PointerReference {
        check: Option<NullCheck>,
    },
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
    /// A closure that tracks its caller, or a callable that hands its caller on to one, handed
    /// where the standard library calls it from more than one of its lines: the runtime hands it
    /// the line of each call, as Rust's calls it there.
    Tracking,
    /// A callable of a type parameter generic code hands where the standard library calls it
    /// from one line, `caller`, through the function trait whose method's line is
    /// `trait_caller`: a closure that tracks its caller, which another crate may hand this code,
    /// is handed those, and any other callable is handed as it is.
    Located {
        caller: CallerLocation,
        trait_caller: CallerLocation,
    },
    FunctionTraitObject {
        trait_id: super::std_item::StdTrait,
        vtable: CallableVtable,
    },
    TraitObject {
        trait_id: TraitId,
        proof: Box<Proof>,
        /// The concrete value's layout, carried by the trait object for dynamic layout queries.
        layout: LayoutSite,
        /// The concrete type, where the trait object owns its value and so drops it, or an `Rc`
        /// made of the pointer it is behind does.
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

/// A struct a `Wrapping` coercion makes: the field that holds the next struct on the way, or what
/// the pointer points at, which is its last; the value of each other field, which is zero-sized,
/// by its index; and what the struct keeps for its destructor, where it has one.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct WrappingLevel {
    pub field: usize,
    pub others: Vec<(usize, Expression)>,
    pub destructor: Option<Destructor>,
}

/// What a worker's message copies a trait object by: the value it was made of, which crosses as
/// itself, with what a decoded collection of it keeps (`WorkerEntry::proofs`).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ObjectCopy {
    pub proofs: Vec<Proof>,
}

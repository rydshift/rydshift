//! The slots of a generic island function the program calls, each a host proxy: a type the
//! export writes, which holds a value of the program's by its entry in the call and implements
//! each trait the slot's bounds require by calling the program's own implementation
//! (`docs/whitepaper/generic-islands.md`). A slot is a type parameter of the function, or an
//! associated type another slot's bound leaves to the program's impl.

use super::crossing::{Access, Borrowed};
use super::homes::Safety;

/// The host proxies of a generic island function.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Proxies {
    /// The function's lifetimes, as every proxy is generic over them, each as the export names
    /// it.
    pub lifetimes: Vec<String>,
    /// Each slot, the function's type parameters in the order its generics declare them and
    /// each associated type after the slot whose bound leaves it free.
    pub slots: Vec<ProxySlot>,
    /// The slot of each slot type of an island value's family, in the family's order, where the
    /// function is the island function of a method of that island value: every other proxy is
    /// generic over them, so that its table calls the method at the island value's own, which
    /// the call that gave it holds. Empty for any other function.
    pub mentions: Vec<usize>,
    /// The visibility each proxy is written at: that of the least visible type of the program's
    /// its impls name, which an impl of a more visible type may not name.
    pub visibility: String,
}

impl Proxies {
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

/// A slot of the function, instantiated at a host proxy.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProxySlot {
    /// Whether the bounds ask for `Copy`: the proxy is, and its copies are of one value of the
    /// program's until one is changed.
    pub copied: bool,
    /// What the proxy implements, the bounds' supertraits among it.
    pub implementations: Vec<ProxyImpl>,
}

/// An impl of a trait for a proxy.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProxyImpl {
    /// The trait with its arguments, as the export names it.
    pub trait_path: String,
    pub implemented: Implemented,
    /// An `unsafe` trait, whose impl states the program's impl keeps its promise.
    pub safety: Safety,
    /// Each associated type the bound fixes, by its name, and the type, as the export names it.
    pub associated: Vec<(String, String)>,
    pub methods: Vec<ProxyMethod>,
}

/// The type an impl of a slot's is for.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Implemented {
    /// The slot's proxy.
    Proxy,
    /// A type of no slot, which the bounds require a trait of at arguments that name the slot's
    /// proxy, as `u32: PartialEq<I::Item>` does: as the export names it. Its methods are called by
    /// the slot's implementations, and a receiver of the type crosses as any value does.
    Type { ty: String },
}

/// A method of a trait a proxy implements by calling the program's implementation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProxyMethod {
    /// Its place among every method the function's proxies forward, which the program's entry
    /// calls it by.
    pub index: u32,
    /// Its place among every method of every trait the slots implement, forwarded or left to
    /// the trait's default, which the resolver finds it by.
    pub ordinal: u32,
    pub name: String,
    pub safety: Safety,
    /// The lifetimes it declares, each as it is written.
    pub lifetimes: Vec<String>,
    pub receiver: Receiver,
    pub arguments: Arguments,
    /// Its own type parameters with their bounds, after its lifetimes, and its `where` clause,
    /// each as the export writes it: empty where it has none.
    pub generics: String,
    pub where_clause: String,
    /// The island value each of its own type parameters is handed to the program as, in order.
    pub island_values: Vec<IslandValueParameter>,
    /// What it takes, its receiver first as `self` where it has one.
    pub inputs: Vec<ProxyInput>,
    pub output: ProxyOutput,
}

/// How a method takes what it takes after its receiver.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arguments {
    /// One by one, as it declares them.
    Separate,
    /// As one tuple, as a function trait's method does: each of its fields is an input of its
    /// own, which crosses on its own, and the program's implementation is the function called.
    Tupled,
}

/// A type parameter of a method's own, which the program holds a value of as an island value.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IslandValueParameter {
    /// The parameter as the method declares it.
    pub parameter: String,
    /// The island value's type, which the driver writes into the crate.
    pub island_value: String,
    /// The module of island values it is written in, as code anywhere names it (`values_path`).
    pub values: String,
    /// Each slot's type its family names, in the family's order.
    pub mentioned: Vec<MentionedSlot>,
    /// Each other of the method's own type parameters its family names, as the method declares
    /// it, in the family's order: its table is made at the island's type of each too.
    pub siblings: Vec<String>,
}

/// A slot's type an island value's family names, which its table is made at.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MentionedSlot {
    /// The slot's type as the island writes it: its proxy, or a type holding one.
    pub ty: String,
    /// The slot, by its place.
    pub slot: usize,
}

/// Whether a method takes a receiver, which is then its first input.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Receiver {
    Taken,
    /// A method of the type and of no value, which the program's implementation of the type is
    /// called for.
    None,
}

/// A value a proxy's method hands the program's implementation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProxyInput {
    /// The type as the export names it, `Self` among it.
    pub ty: String,
    pub crossing: Handed,
    /// How the island keeps what it borrows of what the program leaves of it, where it is lent
    /// to change and borrows.
    pub kept: Option<Kept>,
}

/// How a value a proxy's method takes reaches the program's implementation.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handed {
    /// The island's formatter, which crosses as its options: the program formats into text
    /// with a formatter of them, and the text comes back after the answer, which is a
    /// `fmt::Result`, for the island to write where its formatter writes.
    Formatter,
    /// A value of the proxy of the slot at this place, or a reference to one: the program is
    /// handed the value its entry holds, and takes it where it is moved.
    Proxy { slot: usize, access: Access },
    /// Bytes the island writes through the value's codec, which the program reads: one moved is
    /// given up, so what it shares is counted once.
    Encoded { access: Access },
    /// A shared reference to what crosses as bytes, in a program that reads addresses: the island
    /// writes where it lies, and then as any other.
    Placed,
    /// A value that holds text or a run, moved or copied to a program that reads addresses: the
    /// island writes each text and run of its own in it with where it lies, and then as `Encoded`.
    Addressed { access: Access },
    /// A value that holds values of slots, moved: the island gives it, each slot's value given
    /// up to the program, which reads it with each of those moved into its code.
    Given,
    /// A reference to a value that holds values of slots: the island writes it with each
    /// slot's value lent, which the program reads where it holds it.
    Lent,
    /// A value of the method's own type parameter at this place, or a reference to one: the
    /// program holds it as an island value, by its entry. `replaced` says whether the program may
    /// put another in its place, as it may in any place of a size it knows that it may change.
    IslandValue {
        parameter: usize,
        access: Access,
        replaced: bool,
    },
    /// A value the island keeps, or a reference to one: the program holds it by its handle,
    /// given up to it where it is moved, and shown to it for the call where it is borrowed.
    Kept { access: Access, replaced: bool },
    /// A mutable reference to what crosses as bytes, moved to the program for the call and read
    /// back as the call ends.
    Changed(Place),
    /// The `Rc<Self>` or `Arc<Self>` receiver of the proxy of a trait object both sides share
    /// allocations of: the island gives it up as the pointer to the object, which the program
    /// reads as any argument of its type, the allocation it holds its own object in.
    SharedObject,
}

impl Handed {
    /// Whether the program leaves a value in the place the island lends, which the island reads
    /// as the call ends.
    pub const fn left(self) -> bool {
        match self {
            Handed::IslandValue { replaced, .. } | Handed::Kept { replaced, .. } => replaced,
            Handed::Changed(_) => true,
            Handed::Formatter
            | Handed::Proxy { .. }
            | Handed::Encoded { .. }
            | Handed::Placed
            | Handed::Addressed { .. }
            | Handed::SharedObject
            | Handed::Given
            | Handed::Lent => false,
        }
    }
}

/// What a mutable reference the island lends the program refers to.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Whole,
    Elements,
    Text,
    /// Buffers of vectored io, as `Read::read_vectored` is handed them: the program writes
    /// their bytes and may change what each views among them.
    IoSlices,
}

/// What a proxy's method gives back.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProxyOutput {
    /// The type as the export names it, `Self` among it.
    pub ty: String,
    pub crossing: Answered,
    /// How the island keeps what it borrows, where it borrows: the program's answer lives in
    /// the program, so the island reads it into a value it keeps.
    pub kept: Option<Kept>,
}

/// How the island keeps a part of an answer that borrows for as long as it borrows.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Kept {
    /// A part that borrows nothing, read as itself: its type as the export names it.
    Owned {
        ty: String,
    },
    /// What borrows, read with what it borrows as a parameter of its type is, and held for as
    /// long as it may live.
    Lent {
        lasting: Lasting,
    },
    /// A reference to a value the island keeps, by its handle, which the program holds for as
    /// long as it lends it.
    Handle,
    /// A reference to an error trait object: one the island keeps, by its address, or the
    /// program's, which the program lends by its handle for the export's call.
    Error,
    /// An island value of the method's own, by its entry, which the island takes out of the
    /// table `table` as its type `ty`, each as the export names it.
    IslandValue {
        table: String,
        ty: String,
    },
    Option(Box<Kept>),
    Result(Box<Kept>, Box<Kept>),
    Tuple(Vec<Kept>),
    Vec(Box<Kept>),
    /// The elements of a slice, which end where they do.
    Slice(Box<Kept>),
}

/// For how long the island keeps what a reference of an answer borrows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lasting {
    /// For the export's call, which every lifetime of the function lies within.
    Call,
    /// For the rest of the run, as the reference is `'static`.
    Run,
}

/// How what the program's implementation gives back reaches the island.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answered {
    /// A value of the slot at this place: the program keeps it as a new entry of the call, and
    /// the island holds a proxy of that entry.
    Proxy { slot: usize },
    /// Bytes the program writes through the value's codec, which the island reads: each value
    /// of a slot it holds kept by the program as a new entry of the call, which the island
    /// holds a proxy of.
    Decoded,
    /// A value of the method's own type parameter at this place, which the program gives back
    /// as the island value it holds it by: the island takes it out again as its own type.
    IslandValue { parameter: usize },
    /// A reference to a value of the slot at this place, as `Iterator::by_ref` gives: the
    /// program answers whether it is to the value the method is called on, which the island
    /// gives back as the reference it called the method by, or else lends the value as a new
    /// entry of the call, which the island keeps a proxy of for the call. `within` says whether
    /// the reference is the answer or what an `Option` holds.
    Referenced {
        slot: usize,
        borrowed: Borrowed,
        within: ReferenceIn,
    },
}

/// Where a referenced answer's reference is: the answer itself, or the value of an `Option`,
/// which the program writes as whether there is one before it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReferenceIn {
    Answer,
    Option,
}

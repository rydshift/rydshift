//! Why an item cannot be an island function, and why a value cannot cross.

use std::fmt;

use crate::symbol::SymbolId;

/// Why an item cannot be reached through an export of an island.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CannotCross {
    NotAFunction,
    /// A method a trait provides, which is a function of each type that implements the trait
    /// and of none by itself.
    ProvidedMethod,
    Generic,
    Async,
    /// It is declared in something that is not a module, where no export could name it. A
    /// function written in the body of an item goes with that item and never gets here, so
    /// this guards what the export is written as.
    OutsideModule,
    /// Its module is not source the export could be written into.
    ModuleFromMacro,
    ModuleWithoutFile,
    /// The module's file is the source of another module too, which would get the export as
    /// well.
    ModuleFileShared,
    /// Code follows the module's closing brace on its line, and would move along the line
    /// with the export written before it.
    CodeAfterModule,
    /// Its impl is not source the export could name it through.
    ImplFromMacro,
    /// Its impl names its type or its trait by a path that starts from the impl's own
    /// module somewhere other than its beginning.
    ImplNamedFromWithin,
    /// It asks where it was called from, and the export is nowhere in the program.
    TrackCaller,
    Parameter {
        name: String,
        ty: Uncrossed,
    },
    Output {
        ty: Uncrossed,
    },
    /// A value it takes or gives would stay in the island, and its type is one translated
    /// code builds values of itself.
    Translated {
        name: String,
    },
    /// A value as wide as a pointer, where the island's pointers are not as wide as the ones
    /// the crate was analysed with.
    Width {
        ty: String,
        analysed: u32,
        island: u32,
    },
    /// A type parameter no host proxy can stand for, as the program calls the function.
    Unproxied {
        parameter: String,
        why: Box<Unproxied>,
    },
}

/// What keeps a type parameter of a generic function from being instantiated at a host proxy.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Unproxied {
    /// A const parameter, which no value of the program's stands for.
    Const,
    /// A bound that requires something of another type, which names the parameter.
    OtherBound { bound: String },
    /// A trait with an associated constant, which an impl states before any value exists.
    AssociatedConstant { trait_name: String, name: String },
    /// An associated type the bound leaves to the impl, which no proxy stands for as `why`
    /// says.
    Associated {
        trait_name: String,
        name: String,
        why: Box<Unproxied>,
    },
    /// An associated type whose bounds ask for the same associated type of it again, which no
    /// finite set of proxies stands for.
    Recursive { trait_name: String, name: String },
    /// An associated type that is generic.
    GenericAssociatedType { trait_name: String, name: String },
    /// A method that is generic, `async`, or takes its receiver as no proxy holds it.
    Method {
        trait_name: String,
        name: String,
        why: Box<UnproxiedMethod>,
    },
    /// `Copy`, which no proxy that lets the program drop its value is.
    Copy,
    /// A function trait, which no proxy implements outside the standard library.
    FunctionTrait { trait_name: String },
    /// A trait only the compiler implements.
    Builtin { trait_name: String },
    /// A parameter none of the function's arguments names, where another is an `impl Trait`
    /// in an argument's place, so the export can neither name it nor have rustc infer it.
    Uninferred,
}

/// What keeps a method of a trait from being forwarded by a host proxy.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum UnproxiedMethod {
    /// A const parameter of its own.
    Constant {
        name: String,
    },
    /// A type parameter of its own that no island value stands for, and why.
    IslandValue {
        parameter: String,
        why: Box<Unproxied>,
    },
    /// A type parameter of its own whose bound names a type of the program's.
    Mentions {
        parameter: String,
        bound: String,
    },
    /// A signature the driver could not read, which is a fault of the driver's: what of it.
    Unreadable {
        what: String,
    },
    /// A type its signature names that no path from the crate's root reaches.
    Unnameable {
        ty: String,
    },
    Async,
    /// It returns an `impl Trait`, whose type an impl leaves unnamed and no proxy states.
    Opaque,
    Receiver {
        ty: String,
    },
    Parameter {
        ty: Uncrossed,
    },
    Output {
        ty: Uncrossed,
    },
}

impl fmt::Display for UnproxiedMethod {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnproxiedMethod::Constant { name } => {
                write!(formatter, "is generic over the constant `{name}`")
            }
            UnproxiedMethod::IslandValue { parameter, why } => {
                write!(formatter, "is generic over `{parameter}`, which {why}")
            }
            UnproxiedMethod::Mentions { parameter, bound } => write!(
                formatter,
                "is generic over `{parameter}`, whose bound `{bound}` names a type of the program's"
            ),
            UnproxiedMethod::Unreadable { what } => write!(
                formatter,
                "has a signature rydshift could not read, at `{what}`; this is a bug in rydshift"
            ),
            UnproxiedMethod::Unnameable { ty } => {
                write!(
                    formatter,
                    "names `{ty}`, which no path from the crate's root reaches"
                )
            }
            UnproxiedMethod::Async => formatter.write_str("is `async`"),
            UnproxiedMethod::Opaque => formatter.write_str(
                "returns an `impl Trait`, whose type an impl leaves unnamed and no proxy states",
            ),
            UnproxiedMethod::Receiver { ty } => {
                write!(formatter, "takes its receiver as a `{ty}`")
            }
            UnproxiedMethod::Parameter { ty } => write!(formatter, "takes {ty}"),
            UnproxiedMethod::Output { ty } => write!(formatter, "returns {ty}"),
        }
    }
}

impl fmt::Display for Unproxied {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unproxied::Const => formatter.write_str("is a const parameter"),
            Unproxied::OtherBound { bound } => {
                write!(formatter, "is named by the bound `{bound}` of another type")
            }
            Unproxied::AssociatedConstant { trait_name, name } => write!(
                formatter,
                "is bound by `{trait_name}`, whose associated constant `{name}` an impl states before any value exists"
            ),
            Unproxied::Associated {
                trait_name,
                name,
                why,
            } => write!(
                formatter,
                "is bound by `{trait_name}`, whose associated type `{name}` {why}"
            ),
            Unproxied::Recursive { trait_name, name } => write!(
                formatter,
                "is bound by `{trait_name}`, whose associated type `{name}` is bound by it again, so no finite set of proxies stands for it"
            ),
            Unproxied::GenericAssociatedType { trait_name, name } => write!(
                formatter,
                "is bound by `{trait_name}`, whose associated type `{name}` is generic"
            ),
            Unproxied::Method {
                trait_name,
                name,
                why,
            } => write!(
                formatter,
                "is bound by `{trait_name}`, whose method `{name}` {why}"
            ),
            Unproxied::Copy => formatter.write_str(
                "is bound by `Copy`, and a value of the program's is dropped by the program",
            ),
            Unproxied::FunctionTrait { trait_name } => write!(
                formatter,
                "is bound by the function trait `{trait_name}`"
            ),
            Unproxied::Builtin { trait_name } => write!(
                formatter,
                "is bound by `{trait_name}`, which only the compiler implements"
            ),
            Unproxied::Uninferred => formatter.write_str(
                "is named by none of its arguments, and another is an `impl Trait` in an argument's place, so the export can neither name it nor infer it",
            ),
        }
    }
}

impl CannotCross {
    /// The type of the crate whose values, kept in the island, would let the function cross.
    pub fn seed(&self) -> Option<SymbolId> {
        match self {
            CannotCross::Parameter { ty, .. } | CannotCross::Output { ty } => ty.seed,
            CannotCross::NotAFunction
            | CannotCross::ProvidedMethod
            | CannotCross::Generic
            | CannotCross::Async
            | CannotCross::OutsideModule
            | CannotCross::ModuleFromMacro
            | CannotCross::ModuleWithoutFile
            | CannotCross::ModuleFileShared
            | CannotCross::CodeAfterModule
            | CannotCross::ImplFromMacro
            | CannotCross::ImplNamedFromWithin
            | CannotCross::TrackCaller
            | CannotCross::Translated { .. }
            | CannotCross::Width { .. }
            | CannotCross::Unproxied { .. } => None,
        }
    }
}

impl fmt::Display for CannotCross {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CannotCross::NotAFunction => formatter.write_str("it is not a function"),
            CannotCross::ProvidedMethod => {
                formatter.write_str("it is a method its trait provides")
            }
            CannotCross::Generic => formatter.write_str("it is generic"),
            CannotCross::Async => formatter.write_str("it is `async`"),
            CannotCross::OutsideModule => {
                formatter.write_str("it is not declared directly in a module")
            }
            CannotCross::ModuleFromMacro => {
                formatter.write_str("the module it is declared in is written by a macro")
            }
            CannotCross::ModuleWithoutFile => {
                formatter.write_str("the module it is declared in has no source file")
            }
            CannotCross::ModuleFileShared => formatter.write_str(
                "the file of the module it is declared in is the source of another module too",
            ),
            CannotCross::CodeAfterModule => formatter.write_str(
                "the closing brace of the module it is declared in has code after it on the same line",
            ),
            CannotCross::ImplFromMacro => formatter.write_str("its impl is written by a macro"),
            CannotCross::ImplNamedFromWithin => formatter.write_str(
                "its impl names a type or a trait by a path that starts from its own module inside the name",
            ),
            CannotCross::TrackCaller => formatter.write_str("it is `#[track_caller]`"),
            CannotCross::Parameter { name, ty } => {
                write!(formatter, "its parameter `{name}` is {ty}")
            }
            CannotCross::Output { ty } => write!(formatter, "it returns {ty}"),
            CannotCross::Translated { name } => write!(
                formatter,
                "a `{name}` it takes or gives would stay in the island, and translated code has values of its own of that type"
            ),
            CannotCross::Width {
                ty,
                analysed,
                island,
            } => write!(
                formatter,
                "a `{ty}` is {analysed} bits where the crate is analysed and {island} in the island"
            ),
            CannotCross::Unproxied { parameter, why } => write!(
                formatter,
                "it is generic, and its type parameter `{parameter}` {why}"
            ),
        }
    }
}

/// A type whose values do not cross to an island.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Uncrossed {
    /// The type, as Rust prints it.
    pub ty: String,
    /// The type it is a part of, when it is not the whole of what would cross.
    pub within: Option<String>,
    /// What it is about the type, when that is more than what kind of type it is.
    pub why: Option<Why>,
    /// The outermost struct or enum of the crate it is a part of, or is, which a handle could
    /// hold: kept in the island, that type's values would cross by their handles.
    pub seed: Option<SymbolId>,
}

/// What keeps a type of the crate from crossing as bytes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Why {
    Generic,
    /// It is declared in a function, where nothing outside can name it.
    Local,
    /// Its half of the codec has nowhere to be written.
    Unplaced(Box<CannotCross>),
    /// A tuple of more fields than the codec has.
    LongTuple,
    /// It is owned, inside a parameter that borrows: the export can lend what it holds and
    /// cannot give it away.
    OwnedInBorrow,
    /// An array whose length is a parameter.
    UnknownLength,
    /// A value of it stays in an island, and the handle to it crosses only by itself, or in
    /// what is lent behind a shared reference.
    Held,
    /// A value of it stays in an island and may change through a shared reference, which the
    /// copy of it a value lent behind one holds would not.
    Interior,
    /// It borrows for as long as the program runs, and what an export lends lives for the
    /// call.
    Static,
    /// It is a reference to a value whose address the crate may read, which a copy that
    /// crosses in its place does not have.
    Addressed,
    /// A value of it stays in an island, and may borrow what the export holds for the call
    /// alone.
    BorrowsLent,
    /// It is a reference to what holds an `io::Error`, given back as a reference to the error's
    /// payload where it is, and may borrow what the export holds for the call alone.
    ShowsLent,
    /// It is a linked crate's type whose fields the crate cannot all name, or cannot build a
    /// value of from them.
    Sealed,
    /// It is the key of an ordered or a hashed collection, and is compared or hashed by code of
    /// the program, which rebuilding the collection on the other side would call where the
    /// program does not.
    ComparedKey,
    /// It is a hash map or set whose entries an island keeps where their hashes put them, and a
    /// copy of its entries rebuilt on the other side puts elsewhere.
    HashedPlaces,
    /// It is the standard library's `RandomState`, which hands over the keys it hashes with only
    /// in an island whose standard library rydshift compiles.
    HiddenKeys,
    /// It is the value of an allocation the program and the island share, and may change
    /// through a shared reference, which the other side's copy would not.
    SharedInterior,
    /// It is inside the value of an allocation the program and the island share, whose copy on
    /// each side would hold it.
    SharedWithin,
    /// It is an element of a slice the program and the island share, and its destructor runs
    /// code of the program, which the copy of the side that does not drop it would run too.
    SharedDestructor,
}

impl fmt::Display for Why {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::Generic => formatter.write_str("is generic"),
            Why::Local => formatter.write_str("is declared in a function"),
            Why::Unplaced(reason) => write!(formatter, "has nowhere for its codec: {reason}"),
            Why::LongTuple => formatter.write_str("has more than eight fields"),
            Why::OwnedInBorrow => formatter.write_str("is owned beside what is borrowed"),
            Why::UnknownLength => formatter.write_str("has a length that is not known"),
            Why::Held => formatter.write_str(
                "stays in the island, and no value that crosses but one lent behind a shared reference can hold it",
            ),
            Why::Interior => formatter.write_str(
                "stays in the island and may change through a shared reference, which the copy lent in its place would not",
            ),
            Why::Static => formatter.write_str("borrows for as long as the program runs"),
            Why::Addressed => formatter.write_str(
                "refers to a value whose address the crate reads, which a copy would not have",
            ),
            Why::BorrowsLent => formatter.write_str(
                "stays in the island, and may borrow a parameter the island holds for the call alone",
            ),
            Why::ShowsLent => formatter.write_str(
                "is given back as a reference to its error's payload, and may borrow a parameter the island holds for the call alone",
            ),
            Why::Sealed => {
                formatter.write_str("is a type of another crate that this crate cannot build")
            }
            Why::ComparedKey => formatter.write_str(
                "is compared or hashed by code of the program, which rebuilding the collection on the other side would call again",
            ),
            Why::HashedPlaces => formatter.write_str(
                "keeps its entries where their hashes put them, and a copy rebuilt on the other side puts them elsewhere",
            ),
            Why::HiddenKeys => formatter.write_str(
                "hides the keys it hashes with, which only an island's standard library that rydshift compiles hands over",
            ),
            Why::SharedInterior => formatter.write_str(
                "is shared by the program and the island, and may change through a shared reference, which the other side's copy would not",
            ),
            Why::SharedWithin => formatter.write_str(
                "is inside a value the program and the island share, whose copy on each side would hold it",
            ),
            Why::SharedDestructor => formatter.write_str(
                "is an element of a slice the program and the island share, and has a destructor of the program's, which each side's copy would run",
            ),
        }
    }
}

impl fmt::Display for Uncrossed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ty = &self.ty;
        match (&self.within, &self.why) {
            (None, None) => write!(formatter, "a `{ty}`"),
            (None, Some(why)) => write!(formatter, "a `{ty}`, which {why}"),
            (Some(whole), None) => {
                write!(formatter, "a `{whole}`, and a `{ty}` does not cross")
            }
            (Some(whole), Some(why)) => write!(formatter, "a `{whole}`, and a `{ty}` {why}"),
        }
    }
}

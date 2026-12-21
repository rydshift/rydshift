//! Why an item cannot be an island function, and why a value cannot cross.

use std::fmt;

use crate::symbol::SymbolId;

/// Why an item cannot be reached through an export of an island.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CannotCross {
    NotAFunction,
    /// A method a trait requires, which is a function of each type that implements the trait and
    /// has no body of its own.
    RequiredMethod,
    Generic,
    Async,
    /// It takes or gives a value that crosses by an adapter, which the crate is analysed again
    /// with.
    Adapts,
    /// It crosses by an adapter, and const code, which no island runs, may call it, where no
    /// function can be written beside it or its two bodies would give two types.
    AdaptedConst,
    /// It crosses by an adapter, and its body is written by a macro, so nothing can be written in
    /// its place.
    AdaptedBody,
    /// A value it takes or gives crosses as an island value whose code cannot be written where
    /// it must be.
    IslandValue {
        ty: String,
        why: Box<UnproxiedMethod>,
    },
    /// A future it takes answers a value that crosses by an adapter itself.
    FutureAdapts {
        ty: String,
    },
    /// A struct or an enum it takes or gives holds what crosses by an adapter, and its module
    /// cannot take the value apart or make one: a field is private to another module, or another
    /// crate may add to it.
    RecordUnreached {
        ty: String,
    },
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
    Parameter {
        name: String,
        ty: Uncrossed,
    },
    Output {
        ty: Uncrossed,
    },
    /// A value it takes or gives would stay in the island, and its type is one translated
    /// code builds values of itself. Seeded, the type keeps every value in the island.
    Translated {
        name: String,
        ty: SymbolId,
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
    /// An instance the program makes of a generic function no host proxy can stand in for, at
    /// `arguments`, which cannot cross.
    Instance {
        arguments: String,
        why: Box<CannotCross>,
    },
    /// A generic argument of an instance that no source names, as a closure, or that only the
    /// function declaring it can name.
    Unnamed {
        name: String,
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
    /// A function trait, which no proxy implements outside the standard library.
    FunctionTrait { trait_name: String },
    /// A trait only the compiler implements.
    Builtin { trait_name: String },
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
    /// What its island values name is private to `module`, which nothing can be written into.
    Unhomed {
        module: String,
        why: CannotCross,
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
            UnproxiedMethod::Unhomed { module, why } => write!(
                formatter,
                "names what is private to `{module}`, where the island value's code would be written, but {why}"
            ),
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
            Unproxied::FunctionTrait { trait_name } => {
                write!(formatter, "is bound by the function trait `{trait_name}`")
            }
            Unproxied::Builtin { trait_name } => write!(
                formatter,
                "is bound by `{trait_name}`, which only the compiler implements"
            ),
        }
    }
}

impl CannotCross {
    /// The type of the crate whose values, kept in the island, would let the function cross.
    pub fn seed(&self) -> Option<SymbolId> {
        match self {
            CannotCross::Parameter { ty, .. } | CannotCross::Output { ty } => ty.seed,
            CannotCross::Translated { ty, .. } => Some(*ty),
            CannotCross::NotAFunction
            | CannotCross::RequiredMethod
            | CannotCross::Generic
            | CannotCross::Async
            | CannotCross::Adapts
            | CannotCross::AdaptedConst
            | CannotCross::AdaptedBody
            | CannotCross::FutureAdapts { .. }
            | CannotCross::IslandValue { .. }
            | CannotCross::RecordUnreached { .. }
            | CannotCross::OutsideModule
            | CannotCross::ModuleFromMacro
            | CannotCross::ModuleWithoutFile
            | CannotCross::ModuleFileShared
            | CannotCross::CodeAfterModule
            | CannotCross::ImplFromMacro
            | CannotCross::Width { .. }
            | CannotCross::Unproxied { .. }
            | CannotCross::Unnamed { .. } => None,
            CannotCross::Instance { why, .. } => why.seed(),
        }
    }
}

impl fmt::Display for CannotCross {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CannotCross::NotAFunction => formatter.write_str("it is not a function"),
            CannotCross::RequiredMethod => {
                formatter.write_str("it is a method its trait requires")
            }
            CannotCross::Generic => formatter.write_str("it is generic"),
            CannotCross::Async => formatter.write_str("it is `async`"),
            CannotCross::Adapts => formatter.write_str("it crosses by an adapter"),
            CannotCross::AdaptedConst => formatter.write_str(
                "it is a `const fn` of a trait's impl, or one that gives an `impl Trait`, and takes or gives a trait object, a future or a function pointer",
            ),
            CannotCross::AdaptedBody => formatter.write_str(
                "it takes or gives a trait object, a future or a function pointer, and its body is written by a macro",
            ),
            CannotCross::IslandValue { ty, why } => write!(
                formatter,
                "a `{ty}` it takes or gives stays in the island, and its island value {why}"
            ),
            CannotCross::FutureAdapts { ty } => write!(
                formatter,
                "it takes a `{ty}`, whose answer is or holds a trait object, a future or a function pointer"
            ),
            CannotCross::RecordUnreached { ty } => write!(
                formatter,
                "it takes or gives a `{ty}`, which holds a trait object, a future or a function pointer, and has fields its module cannot reach or is another crate's to add to"
            ),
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
            CannotCross::Parameter { name, ty } => {
                write!(formatter, "its parameter `{name}` is {ty}")
            }
            CannotCross::Output { ty } => write!(formatter, "it returns {ty}"),
            CannotCross::Translated { name, .. } => write!(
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
            CannotCross::Instance { arguments, why } => {
                write!(formatter, "it is generic, and at `{arguments}` {why}")
            }
            CannotCross::Unnamed { name } => write!(
                formatter,
                "`{name}` has no name the island could instantiate it at"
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
    /// It is declared in a function, where nothing outside can name it.
    Local,
    /// Its half of the codec has nowhere to be written.
    Unplaced(Box<CannotCross>),
    /// An array whose length is a parameter.
    UnknownLength,
    /// A value of it stays in an island, and what holds it crosses as a copy the island would
    /// hold beside it.
    Held,
    /// It is lent to be changed for as long as the program runs, and what an export is lent to
    /// change is given back as the call ends.
    Static,
    /// A value of it stays in an island and may change through a shared reference from another
    /// thread, which the copy of it a value lent behind one holds would not.
    Interior,
    /// It is a reference to a value whose address the crate may read, which a copy that
    /// crosses in its place does not have.
    Addressed,
    /// A value of it stays in an island, and may borrow what the export holds for the call
    /// alone.
    BorrowsLent,
    /// It is a linked crate's type whose fields the crate cannot all name, or cannot build a
    /// value of from them.
    Sealed,
    /// A value of it stays in an island and has drop glue at this instance, while its type is
    /// `Copy` at others, whose values the program frees when nothing reaches them: one of this
    /// instance would be dropped then too, not where Rust drops it.
    DroppedUncopied,
}

impl fmt::Display for Why {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::Local => formatter.write_str("is declared in a function"),
            Why::DroppedUncopied => formatter.write_str(
                "stays in the island and is dropped where Rust drops it, while the values of its type's `Copy` instances are freed when nothing reaches them",
            ),
            Why::Unplaced(reason) => write!(formatter, "has nowhere for its codec: {reason}"),
            Why::UnknownLength => formatter.write_str("has a length that is not known"),
            Why::Held => formatter.write_str(
                "stays in the island, and crosses with what holds it only where that is moved or lent to the island",
            ),
            Why::Static => {
                formatter.write_str("is lent to be changed for as long as the program runs")
            }
            Why::Interior => formatter.write_str(
                "stays in the island and may change through a shared reference, which the copy lent in its place would not",
            ),
            Why::Addressed => formatter.write_str(
                "refers to a value whose address the crate reads, which a copy would not have",
            ),
            Why::BorrowsLent => formatter.write_str(
                "stays in the island, and may borrow a parameter the island holds for the call alone",
            ),
            Why::Sealed => {
                formatter.write_str("is a type of another crate that this crate cannot build")
            }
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

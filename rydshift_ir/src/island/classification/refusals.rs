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
    /// module somewhere other than its beginning, or with a lifetime.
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
            | CannotCross::Width { .. } => None,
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
                "its impl names a type or a trait with a lifetime, or by a path that starts from its own module inside the name",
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
    /// A value of it stays in an island, and the handle to it crosses only by itself.
    Held,
    /// It borrows for as long as the program runs, and what an export lends lives for the
    /// call.
    Static,
    /// A value of it stays in an island, and may borrow what the export holds for the call
    /// alone.
    BorrowsLent,
    /// It is a reference to what holds an `io::Error`, given back as a reference to the error's
    /// payload where it is, and may borrow what the export holds for the call alone.
    ShowsLent,
    /// It is a linked crate's type whose fields the crate cannot all name, or cannot build a
    /// value of from them.
    Sealed,
    /// It is the key of an ordered collection, and is compared by code of the program, which
    /// rebuilding the collection on the other side would call where the program does not.
    ComparedKey,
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
            Why::Held => {
                formatter.write_str("stays in the island, and no value that crosses can hold it")
            }
            Why::Static => formatter.write_str("borrows for as long as the program runs"),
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
                "is compared by code of the program, which rebuilding the collection on the other side would call again",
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

//! What classification learns about a crate before any of it is resolved.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;

use super::manifest::{ForeignImport, LayoutFact, Position, Unit};
use crate::island::home::{Convention, DirectParam, Scalar};
use crate::need::NeedSite;
use crate::symbol::{ModuleId, SpanId, SymbolId};
use crate::translation::Panics;

/// What a need is charged to: the item it is in, or the module for something that is not an
/// item of the IR.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Owner {
    Item(SymbolId),
    Module(ModuleId),
}

/// An item that does something an output language may have no exact form for, and where.
#[derive(Debug)]
pub struct ItemNeeds {
    pub owner: Owner,
    /// The module the owner is in.
    pub module: ModuleId,
    pub sites: Vec<NeedSite>,
}

/// What is known of a crate's items before any is resolved.
#[derive(Default, Debug)]
pub struct Classification {
    /// Every item that has a need.
    pub needs: Vec<ItemNeeds>,
    /// For each item written inside the body of another, that other item. Nothing outside
    /// the body can name such an item, so whatever it needs, the item around it needs too.
    pub enclosing: BTreeMap<SymbolId, SymbolId>,
    /// For each item that has a need, and each item one is written in: what it would be as
    /// an island, or why it cannot be one.
    pub candidates: BTreeMap<SymbolId, Result<Candidate, CannotCross>>,
    /// For each item of the crate, what can reach it.
    pub reach: BTreeMap<SymbolId, Reach>,
    /// Each static that holds state, and what names it.
    pub stateful: BTreeMap<SymbolId, BTreeSet<Owner>>,
    /// Each `thread_local!` key whose value has a destructor: a thread drops them in one list,
    /// in the reverse of the order it made them.
    pub thread_local_drops: BTreeSet<SymbolId>,
    /// The structs and enums of the crate that a candidate's values are made of.
    pub records: BTreeMap<SymbolId, Record>,
    /// Each struct, enum and union of the crate that has a need, and each linked type whose
    /// values stay in its crate's island: what it is as a handle, or why it cannot be one.
    pub handles: BTreeMap<SymbolId, Result<HandleType, Why>>,
    /// For each of those, every local item whose body reaches its representation, reading its
    /// fields, building a value of it or telling its variants apart, and where it first does.
    pub representations: BTreeMap<SymbolId, BTreeMap<Owner, SpanId>>,
    /// For each of those, every local item whose body has a value of it.
    pub mentions: BTreeMap<SymbolId, BTreeSet<Owner>>,
    /// For each of those, every impl of a trait for it and everything in that impl: what
    /// reaches one holds a value of the type, or names the type.
    pub trait_impls: BTreeMap<SymbolId, BTreeSet<SymbolId>>,
    /// The types whose values stay in the island because a function could not cross with them
    /// otherwise, as an earlier selection found (`Selection::seeds`).
    pub seeded: BTreeSet<SymbolId>,
    /// The crate's structs and enums that another crate cannot build a value of: one that a
    /// function only an island runs takes or gives is kept, since no crate could cross it.
    pub sealed: BTreeSet<SymbolId>,
    /// For each of those that has one, its destructor and the impl it is in.
    pub destructors: BTreeMap<SymbolId, BTreeSet<SymbolId>>,
    /// The functions and methods the build's configuration sets aside by name, whatever they
    /// need.
    pub forced: BTreeSet<SymbolId>,
    /// What names a linked crate's function that only an island runs, generic code another
    /// crate instantiates in its own island, with the first such function and where it is
    /// named: each is set aside with it.
    pub island_callers: BTreeMap<Owner, (SymbolId, SpanId)>,
    /// The constructors of the types whose values may stay in the island, each with its type:
    /// each builds a value there of fields that cross, for code that cannot run in the island.
    /// One is a candidate, reached by what builds such a value.
    pub constructors: BTreeMap<SymbolId, SymbolId>,
    /// The layout of every type the crate asks the layout of.
    pub layouts: Vec<LayoutFact>,
    /// What the crate declares in `extern` blocks.
    pub foreign: Vec<ForeignImport>,
    /// For each item whose body calls or names a host binding, the first it does.
    pub platform: BTreeMap<SymbolId, PlatformCall>,
    pub session: Session,
}

/// A host binding an item calls or names: an operation on the platform.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlatformCall {
    /// The binding's path.
    pub binding: String,
    pub span: SpanId,
}

/// How the crate was compiled when it was analysed. An island is the same program only when
/// it is compiled the same way.
#[derive(Default, Clone, PartialEq, Eq, Debug)]
pub struct Session {
    pub crate_name: String,
    /// Whether the crate is a package's library or one of its binaries.
    pub unit: Unit,
    /// The source file of the crate's root module, when it is a file that can be found.
    pub root: Option<PathBuf>,
    /// How many bits a pointer is.
    pub pointer_width: u32,
    /// How many bits the widest atomic is, which `target_has_atomic` answers by.
    pub atomic_width: u64,
    pub overflow_checks: bool,
    pub debug_assertions: bool,
    /// What a panic does, which the island does as the rest of the program does.
    pub panics: Panics,
    /// Whether a dependency the crate links has island functions, which the crate's island
    /// holds where the crate reaches them: a program has one island.
    pub hosts: Hosting,
    /// What names the crate's public items.
    pub audience: Audience,
}

/// What names a crate's public items.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Audience {
    /// The program's own code in the output language: the crate is the package's.
    #[default]
    Program,
    /// Only the Rust crates that link it: the crate is a dependency.
    Crates,
}

/// Whether a crate's island may hold island functions of its dependencies.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hosting {
    #[default]
    Itself,
    /// A dependency it links has island functions.
    Dependencies,
}

/// What can reach an item of the crate.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reach {
    /// More than what names it: a trait it is a method of, or what runs the program.
    Everywhere,
    /// The items that name it, and code outside the crate, which names it as a public function
    /// or a method of a type's own impl.
    Public(BTreeSet<Owner>),
    /// Only the items that name it.
    Named(BTreeSet<Owner>),
}

/// What an item would be as an island.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    /// The name each parameter was given.
    pub names: Vec<String>,
    /// How what it takes and gives crosses.
    pub crossing: Crossing,
    pub home: Home,
    /// A type in what it takes and gives that is as wide as a pointer, as Rust names it.
    pub pointer_sized: Option<String>,
    /// The structs and enums of the crate that what it takes and gives is made of.
    pub records: BTreeSet<SymbolId>,
    /// The types whose values it takes or gives by their handles.
    pub handles: BTreeSet<SymbolId>,
}

/// How the values of a function cross to an island and back.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Crossing {
    /// Each is one value of the machine, or, where the island shares the program's memory, a
    /// slice of them or text it borrows: the export takes and gives them as they are.
    Direct {
        params: Vec<DirectParam>,
        output: Option<Scalar>,
    },
    /// The arguments are bytes the export reads, and so is its answer. Each parameter is
    /// read into a value the export holds, and handed to the function or lent to it.
    Bytes { params: Vec<Lend>, output: Given },
}

impl Crossing {
    pub fn convention(&self) -> Convention {
        match self {
            Crossing::Direct { .. } => Convention::Direct,
            Crossing::Bytes { .. } => Convention::Bytes,
        }
    }
}

/// How an export hands a function a value it read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lend {
    /// The value itself, which the function takes.
    Owned,
    /// What the parameter borrows is held by the export and lent for the call: the
    /// parameter is a shared reference, or is made of them.
    Lent,
    /// The parameter is a mutable reference: what it borrows is held by the export, lent to
    /// be changed, and written back when the call ends, however it ends.
    Changed,
    /// The parameter is a value the island keeps, or a reference to one: the export reads
    /// the handle the host holds it by.
    Handle(Access),
    /// The parameter borrows a slice of values the island keeps: the export reads where the
    /// elements are and how many, and lends the slice there.
    Elements(Borrowed),
    /// The parameter is a formatter: the export reads how it formats, lends a formatter of
    /// the same options, and writes back what was written to it when the call ends, however
    /// it ends.
    Formatter,
}

/// How a function is handed a value the island keeps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Access {
    /// The value itself, which the host gives back.
    Moved,
    /// A copy of a value whose type is `Copy`, read where the host keeps holding it.
    Copied,
    Shared,
    Mutable,
}

/// How a slice of values the island keeps is lent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Borrowed {
    Shared,
    Mutable,
}

/// How what a function gives back is written for the host.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Given {
    /// As bytes, through its codec.
    Encoded,
    /// A value the island keeps, written as the handle the host holds it by from then on.
    Handle,
    /// A reference to a value the island keeps, written as where the value is.
    Shown,
    /// A slice of values the island keeps, written as where its elements are and how many.
    ShownElements,
    /// An option of what is given.
    Option(Box<Given>),
    /// A result of what is given on each side.
    Result(Box<Given>, Box<Given>),
    /// A tuple of what is given in each field, one of them at least no bytes alone.
    Tuple(Vec<Given>),
    /// A vector, each element given as this, then its capacity as its codec writes it.
    Vec(Box<Given>),
    /// A box of what is given.
    Box(Box<Given>),
    /// An array, each element given as this.
    Array(Box<Given>),
}

impl Given {
    /// Whether what is given is bytes and nothing else.
    pub fn is_encoded(&self) -> bool {
        *self == Given::Encoded
    }
}

/// A struct, an enum or a union whose values stay in an island: the host holds each by a
/// handle, and the island drops it when the host lets go.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HandleType {
    /// The type as its module names it.
    pub name: String,
    /// Where the handle's release export is hosted.
    pub hosting: HandleHosting,
    /// Whether code outside the crate can name the type.
    pub exposed: bool,
    /// Whether the type is `Copy`: each copy the host makes is a value of its own, copied in the
    /// island.
    pub copied: bool,
}

/// Where the release export for a type whose values stay in an island lives.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum HandleHosting {
    /// The type belongs to this crate, so its release export is written beside it, naming the
    /// type with each of the `lifetimes` it is generic over elided.
    Local { place: Place, lifetimes: usize },
    /// The type belongs to a linked crate, whose island manifest already owns its release
    /// export, and its copy export where it is `Copy`. A type no island function gives to
    /// translated code has neither.
    Dependency {
        release: Option<String>,
        copy: Option<String>,
    },
}

/// The end of a module, as a place in a source file: where something is written that must
/// be able to name what the module declares, whatever its visibility.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Place {
    /// The source file the module is written in, as it is found on disk.
    pub file: PathBuf,
    /// Where in the file the module ends.
    pub position: Position,
}

/// Where the export of an island function is written, and how it names the function.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Home {
    /// The end of the module the function is declared in.
    pub place: Place,
    /// The function as what is written there names it: through the module for a function
    /// of the module, and through its impl for a method.
    pub function: String,
    pub safety: Safety,
}

/// A struct or an enum of plain data whose values cross as bytes: its own half of the codec
/// is written into the module that declares it, or for a linked type into the crate's root,
/// where the codec's traits are the crate's own.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Record {
    /// The type as the module of the exports beside it names it, without its parameters:
    /// `super::Row` for a type of the crate, the path of a linked type from the root.
    pub name: String,
    /// What a linked type is generic over, in order, each a parameter of its codec's impls.
    pub parameters: Vec<RecordParameter>,
    /// What the linked type's declaration requires of its parameters, each a predicate of a
    /// `where` clause, which its codec's impls require too.
    pub bounds: Vec<String>,
    /// The end of the module the codec is written into.
    pub place: Place,
    pub shape: RecordShape,
    pub crossing: RecordCrossing,
}

/// How a value of a record's type crosses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecordCrossing {
    /// Field by field, both ways.
    Bytes,
    /// A type generic over `lifetimes` lifetimes and nothing else, whose fields borrow: lent to
    /// a function as what each field borrows, which the export holds for the call, or given
    /// back field by field, each as what it borrows, or both.
    Borrowing { lifetimes: usize, ways: Ways },
}

/// Which ways a value that borrows crosses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ways {
    Lent,
    Given,
    Both,
}

impl Ways {
    /// Both these ways and `other`'s.
    pub fn and(self, other: Ways) -> Ways {
        if self == other { self } else { Ways::Both }
    }

    pub fn lends(self) -> bool {
        matches!(self, Ways::Lent | Ways::Both)
    }

    pub fn gives(self) -> bool {
        matches!(self, Ways::Given | Ways::Both)
    }
}

/// A parameter of a linked type a record's codec is generic over, by the name its declaration
/// gives it, which its bounds name it by.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RecordParameter {
    /// A type, which crosses by the codec's traits; `sized` where the declaration does not
    /// relax that.
    Type { name: String, sized: bool },
    /// A constant, of the type named.
    Const { name: String, ty: String },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RecordShape {
    Struct(Fields),
    /// The variants in the order they are declared, each by its name.
    Enum(Vec<(String, Fields)>),
}

/// The fields of a struct or of a variant, as a pattern names them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Fields {
    Unit,
    /// How many, by position.
    Tuple(usize),
    Named(Vec<String>),
}

/// Whether calling a function takes an `unsafe` block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Safety {
    Safe,
    Unsafe,
}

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
    /// Dropping one is something the program can see, and a value that crosses is a copy.
    Destructor,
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
            Why::Destructor => formatter.write_str("has a destructor"),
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

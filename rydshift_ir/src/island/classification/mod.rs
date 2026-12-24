//! What classification learns about a crate before any of it is resolved.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::manifest::{ForeignImport, LayoutFact, Unit};
use crate::call::TypeIdentity;
use crate::need::{Need, NeedSite};
use crate::symbol::{ModuleId, SpanId, SymbolId};
use crate::translation::Panics;

pub mod crossing;
pub mod handles;
pub mod homes;
pub mod proxies;
pub mod records;
pub mod refusals;
pub mod shape;

use crate::island::home::ReadOrder;
use crate::island::lent_layouts::LentLayout;
use crossing::Crossing;
use handles::HandleType;
use homes::Home;
use records::{Record, RecordKey};
use refusals::{CannotCross, Why};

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
    /// For each generic function, what it would be as an island instantiated at host proxies,
    /// or why it cannot be: the export the program calls where no caller in the island stands
    /// in its place.
    pub proxied: BTreeMap<SymbolId, Result<Candidate, CannotCross>>,
    /// The instances the crate makes of each generic function that may be an island function.
    pub instances: BTreeMap<SymbolId, Vec<Instantiated>>,
    /// For each item of the crate, what can reach it.
    pub reach: BTreeMap<SymbolId, Reach>,
    /// Each static that holds state, and what names it.
    pub stateful: BTreeMap<SymbolId, BTreeSet<Owner>>,
    /// Each `thread_local!` key whose value has a destructor: a thread drops them in one list,
    /// in the reverse of the order it made them.
    pub thread_local_drops: BTreeSet<SymbolId>,
    /// The structs and enums a candidate's values are made of, as each crate whose codec
    /// writes one writes it.
    pub records: BTreeMap<RecordKey, Record>,
    /// The lengths of the tuples a candidate's values hold that are longer than the codec's own.
    pub tuples: BTreeSet<usize>,
    /// The structs and enums of the crate an `io::Error` a candidate's values hold may have as
    /// its payload, which cross as their values, by rustc's identity of each type.
    pub payloads: BTreeMap<SymbolId, TypeIdentity>,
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
    /// The items the driver writes for the program's half of island values, which stay
    /// translated: an island function one calls that cannot be one is the error, and calling
    /// it from the island would call the island from itself.
    pub anchored: BTreeSet<SymbolId>,
    /// What names a linked crate's function that only an island runs, generic code another
    /// crate instantiates in its own island, with the first such function and where it is
    /// named: each is set aside with it.
    pub island_callers: BTreeMap<Owner, (SymbolId, SpanId)>,
    /// Whether code of the crate calls what only an island runs of a linked crate whose island
    /// code runs threads: it runs them in this crate's island too.
    pub linked_threads: bool,
    /// The functions whose code, or the code of the crate's they call, reads an address: what
    /// they are lent of text crosses with where it lies in the program.
    pub reads_addresses: BTreeSet<SymbolId>,
    /// The functions whose answer may borrow text or a run they are lent, which is the program's
    /// own where it is.
    pub gives_lent: BTreeSet<SymbolId>,
    /// The constructors of the types whose values may stay in the island, each with its type:
    /// each builds a value there of fields that cross, for code that cannot run in the island.
    /// One is a candidate, reached by what builds such a value.
    pub constructors: BTreeMap<SymbolId, SymbolId>,
    /// How many functions of each signature, by its key, the program may hand the island as
    /// pointers: how many trampolines the island makes of it.
    pub trampolines: BTreeMap<String, u64>,
    /// The layout of every type the crate asks the layout of.
    pub layouts: Vec<LayoutFact>,
    /// What the crate declares in `extern` blocks.
    pub foreign: Vec<ForeignImport>,
    /// For each item whose body calls or names a host binding, the first it does.
    pub platform: BTreeMap<SymbolId, PlatformCall>,
    /// The island's module of the crate's island values, where it has any
    /// (`docs/whitepaper/generic-islands.md`).
    pub island_values: Option<crate::island::shim::values::IslandModule>,
    /// The island functions the adapters of the crate's functions call, and the island's half of
    /// each (`adapters`).
    pub adapting: BTreeSet<SymbolId>,
    pub adapters: Vec<crate::island::manifest::Injection>,
    /// The paths of the crate's items the code written into each module names them by.
    pub renamed: crate::island::renamed::Renamed,
    pub session: Session,
}

impl Classification {
    /// Whether the crate's island runs threads: an item of the crate's needs them, which sets
    /// it aside, or code of the crate runs a linked crate's island code that does.
    pub fn runs_threads(&self) -> bool {
        self.linked_threads
            || self
                .needs
                .iter()
                .flat_map(|item| &item.sites)
                .any(|site| site.need == Need::Threads)
    }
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
    /// What tells the crate from every other of the program (`Origin::identity`).
    pub identity: String,
    /// Whether the crate is a package's library or one of its binaries.
    pub unit: Unit,
    /// The source file of the crate's root module, when it is a file that can be found.
    pub root: Option<PathBuf>,
    /// How many bits a pointer is.
    pub pointer_width: u32,
    /// How many bits the widest atomic is, which `target_has_atomic` answers by.
    pub atomic_width: u64,
    /// How the target's hash tables read their control bytes, which the island's do as well.
    pub table_group: crate::TableGroup,
    /// The numbers the target gives the names of its C library an island numbers as it does.
    pub numbering: crate::island::numbering::Numbering,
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

/// An instance the crate makes of one of its generic functions, as an island function of its own.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Instantiated {
    /// Its generic arguments, as Rust prints them.
    pub arguments: String,
    pub candidate: Result<Candidate, CannotCross>,
    /// The crate's items whose code makes it, each with whatever is written in it.
    pub makers: BTreeSet<SymbolId>,
    /// Whether code of another crate, which the crate instantiates, makes it too.
    pub made_elsewhere: bool,
}

/// What an item would be as an island.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    /// The name each parameter was given.
    pub names: Vec<String>,
    /// How what it takes and gives crosses, and the order it reads its parameters in.
    pub crossing: Crossing,
    pub order: ReadOrder,
    /// Whether its answer says where a shared reference it gives back to a value it was lent
    /// refers among its arguments.
    pub lent_values: crossing::LentValues,
    /// Where the parts of what it is lent lie, where a reference it gives back may be into one.
    pub lent_layouts: Vec<LentLayout>,
    pub home: Home,
    /// A type in what it takes and gives that is as wide as a pointer, as Rust names it.
    pub pointer_sized: Option<String>,
    /// The structs and enums what it takes and gives is made of, as the crate writes them.
    pub records: BTreeSet<RecordKey>,
    /// The types whose values it takes or gives by their handles.
    pub handles: BTreeSet<SymbolId>,
    /// Each type parameter, instantiated at a host proxy, where the function is generic.
    pub proxies: proxies::Proxies,
    /// The names the crate's root gives types its export names and cannot reach.
    pub aliases: BTreeSet<homes::Alias>,
}

//! The Rydshift IR: a resolved Rust program, independent of rustc and of any output language.
//!
//! `resolve` builds it from rustc's analysis; a `Codegen` back end reads nothing else. Every name
//! is already resolved to what it refers to, every expression carries its type, and every std
//! item is an enum variant, so a back end never compares strings or asks what something means.
//!
//! # Generic items and trait selection
//!
//! The generic IR is deliberately symbolic rather than monomorphized. Every function, ADT,
//! trait, and impl owns an ordered `Generics` declaration containing type and const parameters
//! plus its elaborated trait bounds. A type parameter is identified by its owner and parameter
//! index. `Type` represents that parameter directly and represents an unnormalized associated
//! type as a projection containing the complete trait reference and associated-item identity.
//! Lifetimes remain absent because rustc has already checked and erased them.
//!
//! Traits and impls are first-class `Item` variants. A trait owns its supertraits, required and
//! provided methods, associated types, and associated constants. An impl owns its optional trait
//! reference, self type, generic declaration, methods, and associated values. Expanded derives
//! are ordinary impl items; the IR never asks a back end to synthesize Rust's derive semantics.
//! Local associated items use `SymbolId`; standard traits, methods, and associated types are
//! parsed into enums at the resolver boundary.
//!
//! A resolved call names the declared function or trait method, records all type and evaluated
//! const arguments, and has one proof for every runtime-relevant declared bound, in declaration
//! order. A proof is either a selected local/standard/builtin impl with its own arguments, a
//! bound of the enclosing item, a bound of an associated type reached through a trait bound, or a
//! trait-object vtable. Static trait calls name the selected
//! impl method; unresolved dispatch names the trait method plus its proof. Standard trait methods
//! such as `From::from`, `Deref::deref`, `IntoIterator::into_iter`,
//! `FromIterator::from_iter`, and `Index::index` retain that identity and their `Self` type rather
//! than being rewritten into unrelated standard functions. Back ends may choose records or
//! another calling convention, but may not repeat rustc impl selection or inspect types to guess
//! which method was called.

pub mod adt;
pub mod backend;
pub mod body;
pub mod call;
pub mod capacity;
pub mod coercion;
pub mod constructor;
pub mod crossing;
pub mod decisions;
pub mod expression;
pub mod facility;
pub mod format;
pub mod generics;
pub mod held;
pub mod host;
pub mod island;
pub mod item;
pub mod json;
pub mod layout;
pub mod link;
pub mod located;
pub mod need;
pub mod operator;
pub mod pattern;
pub mod places;
pub mod plugin;
pub mod provided;
pub mod reach;
pub mod reexport;
pub mod references;
pub mod shared;
pub mod std_item;
pub mod std_sites;
pub mod symbol;
pub mod translation;
pub mod types;
pub mod walk;
pub mod walk_ref;
pub mod wire;

use std::collections::BTreeMap;

use call::{Proof, TypeIdentity};
use decisions::Decisions;
use island::home::{Island, Reached};
use item::{Code, Item};
use layout::Layouts;
use symbol::{CrateKey, Location, ModuleId, SpanId, SpanLocations, SymbolId, SymbolTable};

/// What a crate is built as.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum CrateKind {
    Library,
    /// A program, with its `main` once that resolved.
    Binary {
        entry: Option<Entry>,
    },
}

/// A program's `main`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Entry {
    pub symbol: SymbolId,
    pub termination: Termination,
}

/// What a `main` returns, which ends the process.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Termination {
    /// `()` or `!`: the process succeeds once `main` returns.
    Unit,
    /// `process::ExitCode`: the process ends with that status.
    ExitCode,
    /// `Result<T, E>`: `Ok` ends the process as `T` does, and `Err` is printed with this proof
    /// of `Debug` and ends it with status 1.
    Result {
        ok: Box<Termination>,
        error: Box<Proof>,
    },
}

/// What every crate of a program decides alike, since a value one makes is read by another, its
/// files name one another and the runtime, and the runtime is the program's.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Program {
    /// What a panic does: unwind, or end the process where it is.
    pub panics: crate::translation::Panics,
    /// The back end's decisions that are the program's.
    pub chosen: decisions::Chosen,
    /// Whether a crate of the program can read a `String`'s capacity, which a back end that
    /// cannot carry one at no cost carries only then. The build decides it once it has
    /// analysed every crate of the program.
    #[serde(default)]
    pub string_capacity: capacity::StringCapacity,
}

/// The family of the target a crate is compiled for, where what the standard library writes
/// depends on it: an `ExitCode`'s `Debug` is a Unix exit status on a Unix target, and an error of
/// the operating system is numbered and told as the target's C library has it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetFamily {
    Unix(ErrorPlatform),
    Other,
}

/// Whose C library a unix target's errors of the operating system are numbered and told as.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrorPlatform {
    /// glibc's, on Linux.
    Linux,
    /// Darwin's, on Apple's systems.
    Darwin,
    /// Another's.
    Other,
}

/// How hashbrown reads a group of a hash table's control bytes on the target the crate is
/// compiled for. A map whose hasher a program sees iterates in an order that follows it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TableGroup {
    /// SSE2 on x86, and LSX on LoongArch: sixteen bytes, matched exactly.
    Wide,
    /// NEON on little-endian AArch64: eight bytes, matched exactly.
    Neon,
    /// The generic implementation over a 64-bit word, which matches a tag by word arithmetic:
    /// hashbrown's own where nothing else is chosen.
    #[default]
    Generic,
    /// The generic implementation over a 32-bit word.
    GenericNarrow,
}

/// A whole resolved crate.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Crate {
    pub name: String,
    pub key: CrateKey,
    /// The files its panic locations name, in the order they were interned.
    pub source_files: Vec<String>,
    /// Where the file of each of the library's own panics the program instantiates is
    /// (`std_sites::location`): none in a dependency, as the program's crate places them.
    pub std_source: Option<StdSource>,
    /// The identities of the types a panic's payload is made of, which the crate that builds the
    /// program hands the runtime with its panic locations.
    pub payload_identities: Option<call::PayloadIdentities>,
    /// rustc's identity of each instance of a composed type the program's code reads the
    /// identity of, of every crate of the program, which the crate that builds the program hands
    /// the runtime with its panic locations: none in a dependency.
    pub composed_identities: Vec<layout::IdentityEntry>,
    /// Where the crate's generated code goes.
    pub origin: Origin,
    /// Where the island its generated code calls into is.
    pub island: island::home::IslandHome,
    /// The structs and enums of the crate an `io::Error` that crosses to its own island holds as
    /// its payload that cross as their values.
    pub island_payloads: Vec<island::payloads::IslandPayload>,
    /// How the keys and elements of the collections that cross to the crate's island hash and
    /// compare, and what builds its maps' hashers, where each does.
    pub island_proofs: Vec<call::Proof>,
    /// Each trait object whose `Rc`s and `Arc`s cross to the crate's island.
    pub island_objects: Vec<island::home::SharedObject>,
    pub kind: CrateKind,
    /// What its items are translated with, of what a scope narrower than the build decides.
    pub decisions: Decisions,
    /// What it decides as every crate of its program does.
    pub program: Program,
    /// Where each standard function the crate calls has integers of its own that the program
    /// holds otherwise than the runtime, which the crate converts at each call.
    pub integer_sites: Vec<(crossing::StdCallee, crossing::IntegerSites)>,
    /// The family of the target the crate is compiled for.
    pub target_family: TargetFamily,
    /// How the target's hash tables read their control bytes.
    pub table_group: TableGroup,
    /// The crate root first, then its modules in path order.
    pub modules: Vec<Module>,
    /// What the code of its modules reads of capacities, which the crates that link it read in
    /// place of its bodies.
    pub capacity: capacity::CapacityReads,
    /// What the session that resolved it keeps of the bodies it wrote out, which its passes read
    /// in their place until its generation reads them back.
    #[serde(skip)]
    pub held: held::HeldItems,
    /// The crates whose items the crate's code reaches, which cross to a back end by their keys
    /// alone (`unlink`).
    #[serde(skip)]
    pub linked: Vec<Linked>,
    /// The items of the crate and of the crates it links.
    pub symbols: SymbolTable,
    /// The layouts its items need and hand on.
    pub layouts: Layouts,
    /// The closures a worker's message may hold, by where each is written: each is made by a
    /// function of what it captured, which the module registers.
    pub crossing_closures: Vec<symbol::SpanId>,
    /// The function values its generic code makes that name none of that code's parameters, by
    /// where each is made: each is one value, which the module registers.
    pub plain_values: Vec<symbol::SpanId>,
    /// Those of them written in generic functions, with the instances each is registered for.
    pub closure_instances: Vec<host::web::workers::ClosureInstances>,
    /// The generic functions that make functions values a worker's message may hold, with the
    /// instances each value is registered for.
    pub value_instances: Vec<host::web::workers::ValueInstances>,
    /// The closures of linked crates' generic functions its messages may hold, with the
    /// instances of each function it makes.
    pub linked_closure_instances: Vec<host::web::workers::LinkedClosureInstances>,
    /// The generic functions of linked crates that make functions values its messages may hold,
    /// with the instances of each it makes.
    pub linked_value_instances: Vec<host::web::workers::LinkedValueInstances>,
}

impl Crate {
    /// The modules of the crates the crate links, then its own, each linked crate read whole
    /// the first time (`link::LinkedItems::load`).
    pub fn all_modules(&self) -> Result<impl Iterator<Item = &Module>, String> {
        let linked = self
            .linked
            .iter()
            .map(|linked| linked.items.load())
            .collect::<Result<Vec<_>, _>>()?;
        Ok(linked.into_iter().flatten().chain(&self.modules))
    }

    /// Its generic island functions reached through an export for each instance it makes, with
    /// those.
    pub fn island_instances(&self) -> Vec<(SymbolId, Vec<TypeIdentity>)> {
        self.modules
            .iter()
            .flat_map(|module| &module.items)
            .flat_map(Item::functions)
            .filter_map(|function| match &function.code {
                Code::Island(Island {
                    reached: Reached::Instances(instances),
                    ..
                }) => Some((
                    function.symbol,
                    instances
                        .each
                        .iter()
                        .map(|instance| instance.identity)
                        .collect(),
                )),
                Code::Island(_) | Code::Body { .. } | Code::Declared { .. } => None,
            })
            .collect()
    }

    /// The computed constant with this key: the crate's own, or one of a crate it links, which is
    /// read only where the crate has none.
    pub fn computed_constant(&self, key: &str) -> Result<Option<&ComputedConst>, String> {
        let own = self
            .modules
            .iter()
            .flat_map(|module| &module.computed)
            .find(|computed| computed.key == key);
        if own.is_some() {
            return Ok(own);
        }
        Ok(self
            .all_modules()?
            .flat_map(|module| &module.computed)
            .find(|computed| computed.key == key))
    }

    /// The crate `key` links, when it is not the crate itself.
    pub fn linked_crate(&self, key: CrateKey) -> Option<&Linked> {
        self.linked.iter().find(|linked| linked.key == key)
    }

    /// The layouts the items of the crate `key`, this one or one it links, need and hand on.
    pub fn layouts_of(&self, key: CrateKey) -> Option<&Layouts> {
        if key == self.key {
            return Some(&self.layouts);
        }
        self.linked_crate(key).map(|linked| &linked.layouts)
    }

    /// The layout the site `site` hands first, where it is known where the code is generated.
    pub fn known_layout(&self, site: layout::LayoutSite) -> Option<&layout::TypeLayout> {
        match self.layouts_of(site.krate)?.site(site.index)?.first()? {
            layout::ArgumentLayout::Known(known) => Some(known),
            layout::ArgumentLayout::Need(_)
            | layout::ArgumentLayout::Requirement(_)
            | layout::ArgumentLayout::Composed(_)
            | layout::ArgumentLayout::Tabled(_)
            | layout::ArgumentLayout::Framed { .. }
            | layout::ArgumentLayout::Unknown
            | layout::ArgumentLayout::Unread => None,
        }
    }

    /// Takes the crates it links out of the crate, with their items, and gives their keys in the
    /// order it links them: what crosses to a back end in another process, which reads them from
    /// where each was kept (`relink`).
    pub fn unlink(&mut self) -> Vec<CrateKey> {
        self.symbols.retain_own();
        std::mem::take(&mut self.linked)
            .into_iter()
            .map(|linked| linked.key)
            .collect()
    }

    /// Links the crates `keys`, in their order, from where each was kept in `links`, as the
    /// session that resolved the crate linked them.
    pub fn relink(&mut self, links: &std::path::Path, keys: &[CrateKey]) -> Result<(), String> {
        for key in keys {
            let library = link::read_library(links, *key)?.ok_or_else(|| {
                format!(
                    "rydshift: the IR of the crate {:016x}, which a crate links, was not kept",
                    key.0
                )
            })?;
            let parts = library.into_linked()?;
            // A back end names the items of a crate it links by all of them.
            parts.linked.items.load()?;
            self.symbols.link(parts.linked.key, parts.symbols);
            self.linked.push(parts.linked);
        }
        Ok(())
    }

    /// Takes where the spans of the crates it links are out of the crate, before a back end
    /// generates it: a back end reports a `SpanId`, and the driver says where it is.
    pub fn take_linked_locations(&mut self) -> LinkedLocations {
        LinkedLocations(
            self.linked
                .iter_mut()
                .map(|linked| (linked.key, std::mem::take(&mut linked.spans)))
                .collect(),
        )
    }
}

/// Where the spans of the crates a crate links are in their sources.
#[derive(Debug, Default)]
pub struct LinkedLocations(BTreeMap<CrateKey, SpanLocations>);

impl LinkedLocations {
    /// Where `span` is in the source of the linked crate it belongs to.
    pub fn get(&self, span: SpanId) -> Option<Location> {
        self.0.get(&span.krate)?.get(span.index)
    }
}

/// A crate another links: its modules, generated with it and named as it names them, and
/// where its generated code is.
#[derive(Debug)]
pub struct Linked {
    pub key: CrateKey,
    pub name: String,
    pub origin: Origin,
    /// Its items, each read where it is named (`link::LinkedItems`).
    pub items: link::LinkedItems,
    /// The symbols by which a crate that reaches them reaches its island functions.
    pub island_symbols: Vec<SymbolId>,
    /// Its types whose values stay in its island.
    pub opaque: Vec<SymbolId>,
    /// Its types bound to the main thread by what their fields hold
    /// (`host::swift::isolation::bound_types`).
    pub bound: Vec<SymbolId>,
    /// Where each of its spans is in its source.
    pub spans: SpanLocations,
    /// The layouts its items need and hand on.
    pub layouts: Layouts,
    /// The closures of its own a worker's message may hold, by where each is written.
    pub crossing_closures: Vec<symbol::SpanId>,
    /// The function values its generic code makes that name none of that code's parameters, by
    /// where each is made: each is one value, which the module registers.
    pub plain_values: Vec<symbol::SpanId>,
    /// Those of them written in generic functions, with the instances each is registered for.
    pub closure_instances: Vec<host::web::workers::ClosureInstances>,
    /// The generic functions that make functions values a worker's message may hold, with the
    /// instances each value is registered for.
    pub value_instances: Vec<host::web::workers::ValueInstances>,
    /// What the crate that links it reads of its bodies, which it holds as declarations
    /// (`link::Holding`): what each unit of its modules names, what its code reads of
    /// capacities, and what each function's body says of the main actor.
    pub units: Vec<reach::ReachUnit>,
    pub capacity: capacity::CapacityReads,
    pub digests: Vec<(SymbolId, host::swift::isolation::BodyDigest)>,
    /// The types shared references to are addressed in its code, as the back end generating the
    /// crate that links it generated it (`places::Addressed`).
    pub addressed: places::Addressed,
}

impl Linked {
    /// Whether it is a published translation whose island functions are in the island of the
    /// program that uses it, which has one copy of each static.
    pub fn holds_published_island(&self) -> bool {
        matches!(self.origin, Origin::Published(_)) && !self.island_symbols.is_empty()
    }
}

/// Where the generated code of a linked crate is.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Origin {
    /// The package being built, at the root of the output, and what it is published as where a
    /// build packages it.
    Package { published: Option<Release> },
    /// A dependency generated in the build, in a directory of its own in the output.
    Dependency { directory: String },
    /// A dependency published as a package of the output language.
    Published(Release),
}

/// A translation of a crate published as a package of the output language.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Release {
    /// What generated code imports it by, or its registry name.
    pub specifier: String,
    /// The version of the crate.
    pub version: String,
}

impl Origin {
    /// What tells the crate `name` from every other of a program: its own name for the package's,
    /// its directory for one generated in the build, and for a published one its name and version,
    /// which the build that packaged it and each that uses it know it by.
    pub fn identity(&self, name: &str) -> String {
        match self {
            Origin::Package { published: None } => name.to_owned(),
            Origin::Package {
                published: Some(release),
            }
            | Origin::Published(release) => format!("{name}@{}", release.version),
            Origin::Dependency { directory } => directory.clone(),
        }
    }
}

/// Where the standard library's source is, below which the file of each of its panics is.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum StdSource {
    /// Where the session of a program's crate reads it.
    Program(String),
    /// As rustc's own build names it: a package's, which a program that places the library's
    /// panics itself does not read, and which names nothing of the machine that packaged it.
    Package(String),
}

impl StdSource {
    pub fn path(&self) -> &str {
        match self {
            StdSource::Program(path) | StdSource::Package(path) => path,
        }
    }
}

/// One Rust module and the items declared directly in it.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Module {
    pub id: ModuleId,
    /// The module's path from the crate root; empty for the root.
    pub path: Vec<String>,
    pub items: Vec<Item>,
    /// The body of each constant its items' generic code computes, which a const argument names
    /// by its key (`call::ConstArgument::Built`).
    pub computed: Vec<ComputedConst>,
    pub reexports: reexport::Reexports,
}

/// A constant generic code computes, as `{ dbl(N) }` is under `generic_const_exprs`: the body
/// rustc keeps of it, resolved in the item it is written in.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct ComputedConst {
    /// Its path and the arguments its item is at, which the expression that names it holds.
    pub key: String,
    /// The item it is written in, whose generics and translation it is computed with.
    pub item: symbol::SymbolId,
    pub body: body::Body,
}

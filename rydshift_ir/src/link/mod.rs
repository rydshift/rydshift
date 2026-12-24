//! What a crate hands the crates that link it: its IR, so that their translated code reaches its
//! items as its own generated code has them. The session that analysed the crate writes it; the
//! session of each crate that depends on it reads it.

mod addressed;
mod header;
mod held;
mod store;

use serde::{Deserialize, Serialize};

pub use addressed::{read_addressed, write_addressed};
pub use held::{
    BodyWriter, bodies_file_name, read_crate, read_crate_declarations, read_library,
    restore_bodies, restore_bodies_for, write_library,
};
pub use store::{Extras, ItemEntry, LinkedItems, ModuleEntry};

use crate::Program;
use crate::call::PayloadIdentities;
use crate::call::TypeIdentity;
use crate::capacity::CapacityReads;
use crate::crossing::{IntegerSites, StdCallee};
use crate::decisions::Decisions;
use crate::host::swift::isolation::BodyDigest;
use crate::island::manifest::IslandBuild;
use crate::layout::{IdentityEntry, Layouts};
use crate::reach::ReachUnit;
use crate::shared::{PoolReader, RecordPlace};
use crate::symbol::{CrateKey, Location, SpanId, SpanLocations, Symbol, SymbolId};
use crate::types::{FloatType, IntType};
use crate::{Linked, Module, Origin, TableGroup, TargetFamily};

/// An item as every session that reads its crate knows it: rustc's hash of the item's path.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct ItemKey(pub u64, pub u64);

/// An item as every build of its crate knows it: its path from the crate root, with rustc's
/// disambiguators (`::values::{impl#1}::add`). An `ItemKey` is not: cargo gives a crate another
/// identity for each profile and dependency graph it is built in, and rustc hashes it into the
/// key of every item.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct ItemPath(pub String);

/// What a session found it cannot translate, kept where it was found.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Diagnostic {
    pub message: String,
    pub location: Location,
    pub help: Option<String>,
    pub note: Option<String>,
}

/// An item of a dependency that cannot be translated. It is reported only where something
/// translated reaches it.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Failure {
    /// The item, and every item declared in it, which fails with it.
    pub symbols: Vec<SymbolId>,
    /// The item's path, as its crate names it.
    pub path: String,
    pub diagnostics: Vec<Diagnostic>,
}

/// A type as a session of another crate rebuilds it: an item by its key, a type parameter by
/// its position among the generics of the item that needs the type.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum PortableType {
    Parameter {
        index: u32,
        name: String,
    },
    Bool,
    Char,
    Str,
    Never,
    Int(IntType),
    Float(FloatType),
    Tuple(Vec<PortableType>),
    Array {
        element: Box<PortableType>,
        length: PortableConst,
    },
    Slice(Box<PortableType>),
    Reference {
        mutable: bool,
        region: PortableRegion,
        pointee: Box<PortableType>,
    },
    Pointer {
        mutable: bool,
        pointee: Box<PortableType>,
    },
    Adt {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
    },
    /// An associated type of a trait at its arguments.
    Projection {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
    },
    /// The type an item's `impl Trait` stands for, at the item's arguments, which the session
    /// that rebuilds it reveals from the item's crate.
    Opaque {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
    },
    /// A trait object, whose existential predicates name their items by keys.
    Dynamic(Vec<PortableExistentialPredicate>),
    /// A function pointer and its higher-ranked signature.
    FunctionPointer {
        inputs_and_output: Vec<PortableType>,
        abi: u8,
        safe: bool,
        c_variadic: bool,
        splatted: Option<u8>,
        bound_regions: Vec<PortableBoundRegionKind>,
    },
    /// The type of a function item.
    FunctionDef {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
        bound_regions: Vec<PortableBoundRegionKind>,
    },
    /// The anonymous type of a closure.
    Closure {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
    },
    CoroutineClosure {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
    },
    Coroutine {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
    },
    CoroutineWitness {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
    },
    /// An inference or error type, or a source type rejected before layout settlement.
    Unportable(String),
}

/// A predicate of a portable trait object. Its erased self type is absent from its arguments.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum PortableExistentialPredicate {
    Trait {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
        bound_regions: Vec<PortableBoundRegionKind>,
    },
    Projection {
        item: ItemKey,
        arguments: Vec<PortableArgument>,
        term: PortableTerm,
        bound_regions: Vec<PortableBoundRegionKind>,
    },
    AutoTrait(ItemKey),
}

/// A lifetime where it can affect a type's identity.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum PortableRegion {
    Erased,
    Static,
    Bound {
        debruijn: u32,
        variable: u32,
        kind: PortableBoundRegionKind,
    },
    Unportable(String),
}

/// The kind of a lifetime introduced by a higher-ranked binder.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum PortableBoundRegionKind {
    Anon,
    NamedForPrinting(String),
    Named(ItemKey),
    ClosureEnv,
}

/// The value an associated type or constant of a trait object is fixed to.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum PortableTerm {
    Type(PortableType),
    Const(PortableConst),
}

/// A composed type of an item's generics whose identity generic code reads: what its identity
/// is looked up by (`ComposedIdentity`), the type and the atoms that key it, which each crate
/// whose code instantiates the item tabulates.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct PortableTemplate {
    /// The item whose generics the type is written in: a function, or an impl.
    pub owner: SymbolId,
    pub template: TypeIdentity,
    pub ty: PortableType,
    pub atoms: Vec<PortableType>,
    /// Whether generic code is handed its layout from the table, beside its identity.
    pub laid_out: bool,
    /// Whether generic code is handed its codec from the table.
    #[serde(default)]
    pub coded: bool,
    /// The associated type generic over parameters of its own, a bound of which the impl that
    /// owns the template proves: the type is written in the impl's generics, the type's own
    /// parameters past them, and its instances are those of the uses of the type's bounds.
    #[serde(default)]
    pub associated: Option<SymbolId>,
}

/// A type an item needs the layout of, and how its callers hand it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct PortableNeed {
    pub ty: PortableType,
    pub kind: NeedKind,
}

/// How an item's callers hand it the layout of a type it needs, weakest first.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum NeedKind {
    /// Read only to grow as Rust's does, and missing where nothing can hand it.
    Soft,
    /// Handed, as what it is built of where the back end composes layouts.
    Hard,
    /// Its identity, rustc's hash of it, which is no function of its parts': handed as the whole
    /// type where the back end hands whole layouts. A back end that composes layouts composes
    /// this one too, and looks its identity up in the program's table (`IdentityEntry`).
    Whole,
}

impl NeedKind {
    /// Whether it must be handed.
    pub fn hard(self) -> bool {
        match self {
            NeedKind::Soft => false,
            NeedKind::Hard | NeedKind::Whole => true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum PortableArgument {
    Type(PortableType),
    Const(PortableConst),
    /// A lifetime, which a layout does not depend on.
    Lifetime(PortableRegion),
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum PortableConst {
    Parameter {
        index: u32,
        name: String,
    },
    /// A value of an integer, `bool` or `char` type, as the bits of its scalar.
    Value(u128),
    /// A constant no other session can rebuild: as rustc writes it.
    Unportable(String),
}

/// A crate as the crates that link it read it.
#[derive(Deserialize, Debug)]
pub struct Library {
    pub key: CrateKey,
    pub name: String,
    /// The files its panic locations name, in the order they were interned.
    pub source_files: Vec<String>,
    /// rustc's identities of a panic's message payloads, where it reaches `String`.
    pub payload_identities: Option<PayloadIdentities>,
    pub origin: Origin,
    /// What its items are translated with.
    pub decisions: Decisions,
    pub program: Program,
    pub integer_sites: Vec<(StdCallee, IntegerSites)>,
    pub target_family: TargetFamily,
    pub table_group: TableGroup,
    /// The crates it links.
    pub links: Vec<CrateKey>,
    /// Its modules, with where the record of each item is.
    pub modules: Vec<ModuleEntry>,
    /// Where each of its spans is in its source.
    pub spans: SpanLocations,
    /// Its items, by the index of their ids.
    pub symbols: Vec<Symbol>,
    /// The key of each of its items.
    pub keys: Vec<(ItemKey, SymbolId)>,
    /// Its items that cannot be translated, none of which is in its modules.
    pub failures: Vec<Failure>,
    /// Its generic functions that only an island runs, which a crate that names one
    /// instantiates in its own island, none of which is in its modules.
    #[serde(default)]
    pub island_only: Vec<SymbolId>,
    /// Its generic island functions reached through an export for each instance it makes, with
    /// those: a crate that names one at another runs what names it in its own island.
    #[serde(default)]
    pub island_instances: Vec<(SymbolId, Vec<TypeIdentity>)>,
    /// Whether what its island runs, or the island of a crate that calls what only an island
    /// runs of it, runs threads: its own code set aside, or a linked crate's it calls there.
    pub island_threads: bool,
    /// Whether its code, or that of a crate it links, makes a raw pointer or writes one with
    /// `{:p}`: where generic code may make a pointer of a place whose address is read.
    pub makes_addresses: bool,
    /// Where how its island is built is, when it has island functions or hosts its
    /// dependencies': read only by its own generation (`island_build`), as a crate that links it
    /// has no use for it.
    pub island: Option<RecordPlace>,
    /// The layouts its items need and hand on.
    pub layouts: Layouts,
    /// Where what the crates that call each of its items read of it beside the item is: the
    /// layouts and codecs it needs and hands (`Extras`).
    pub extras: Vec<(SymbolId, RecordPlace)>,
    /// The symbols by which a crate that reaches them reaches its island functions
    /// (`island::reaching::island_symbols`).
    pub island_symbols: Vec<SymbolId>,
    /// Its types whose values stay in its island.
    pub opaque: Vec<SymbolId>,
    /// Its types bound to the main thread by what their fields hold.
    pub bound: Vec<SymbolId>,
    /// The composed types of its items' generics whose identities generic code reads.
    pub identity_templates: Vec<PortableTemplate>,
    /// rustc's identity of each instance of a composed type its own code instantiates.
    pub composed_identities: Vec<IdentityEntry>,
    /// The closures of its own a worker's message may hold, by where each is written.
    pub crossing_closures: Vec<SpanId>,
    /// The function values its generic code makes that name none of that code's parameters, by
    /// where each is made: each is one value, which the module registers.
    #[serde(default)]
    pub plain_values: Vec<SpanId>,
    /// Those of them written in generic functions, with the instances each is registered for.
    #[serde(default)]
    pub closure_instances: Vec<crate::host::web::workers::ClosureInstances>,
    /// The generic functions that make functions values a worker's message may hold.
    #[serde(default)]
    pub value_instances: Vec<crate::host::web::workers::ValueInstances>,
    /// What a crate that links it reads of its bodies, which it does not hold: what each unit of
    /// its modules names, what its code reads of capacities, and what each function's body
    /// says of the main actor.
    pub units: Vec<ReachUnit>,
    pub capacity: CapacityReads,
    pub digests: Vec<(SymbolId, BodyDigest)>,
    /// The pool its items and values are read from.
    #[serde(skip)]
    pub(crate) pool: Option<std::rc::Rc<PoolReader>>,
}

impl Library {
    /// How its island is built, when it has island functions or hosts its dependencies'.
    pub fn island_build(&self) -> Result<Option<IslandBuild>, String> {
        let Some(place) = self.island else {
            return Ok(None);
        };
        let pool = self
            .pool
            .as_ref()
            .ok_or_else(|| format!("the library of `{}` was read without its pool", self.name))?;
        PoolReader::read(pool, place).map(Some)
    }

    /// The crate as the crate that links it holds it, and its items.
    pub fn into_linked(self) -> Result<LinkedParts, String> {
        let pool = self
            .pool
            .ok_or_else(|| format!("the library of `{}` was read without its pool", self.name))?;
        Ok(LinkedParts {
            linked: Linked {
                key: self.key,
                name: self.name,
                origin: self.origin,
                items: LinkedItems::new(pool, self.modules, self.extras),
                island_symbols: self.island_symbols,
                opaque: self.opaque,
                bound: self.bound,
                spans: self.spans,
                layouts: self.layouts,
                crossing_closures: self.crossing_closures,
                plain_values: self.plain_values,
                closure_instances: self.closure_instances,
                value_instances: self.value_instances,
                units: self.units,
                capacity: self.capacity,
                digests: self.digests,
                addressed: crate::places::Addressed::default(),
            },
            symbols: self.symbols,
            keys: self.keys,
            failures: self.failures,
            island_only: self.island_only,
            island_instances: self.island_instances,
            island_threads: self.island_threads,
            makes_addresses: self.makes_addresses,
            links: self.links,
            identity_templates: self.identity_templates,
            composed_identities: self.composed_identities,
        })
    }
}

/// A `Library` taken apart for the session that links it.
pub struct LinkedParts {
    pub linked: Linked,
    pub symbols: Vec<Symbol>,
    pub keys: Vec<(ItemKey, SymbolId)>,
    pub failures: Vec<Failure>,
    pub island_only: Vec<SymbolId>,
    pub island_instances: Vec<(SymbolId, Vec<TypeIdentity>)>,
    pub island_threads: bool,
    pub makes_addresses: bool,
    pub links: Vec<CrateKey>,
    pub identity_templates: Vec<PortableTemplate>,
    pub composed_identities: Vec<IdentityEntry>,
}

/// `Library`, written from the session that holds the crate's IR.
#[derive(Serialize, Debug)]
pub struct LibraryRef<'ir> {
    pub key: CrateKey,
    pub name: &'ir str,
    pub source_files: &'ir [String],
    pub payload_identities: Option<PayloadIdentities>,
    pub origin: &'ir Origin,
    pub decisions: &'ir Decisions,
    pub program: &'ir Program,
    pub integer_sites: &'ir [(StdCallee, IntegerSites)],
    pub target_family: TargetFamily,
    pub table_group: TableGroup,
    pub links: Vec<CrateKey>,
    #[serde(skip)]
    pub modules: &'ir [Module],
    pub spans: &'ir SpanLocations,
    pub symbols: &'ir [Symbol],
    pub keys: &'ir [(ItemKey, SymbolId)],
    pub failures: &'ir [Failure],
    pub island_only: &'ir [SymbolId],
    pub island_instances: Vec<(SymbolId, Vec<TypeIdentity>)>,
    pub island_threads: bool,
    pub makes_addresses: bool,
    /// Written as a record of its own, beside the header (`Header::island`).
    #[serde(skip)]
    pub island: Option<&'ir IslandBuild>,
    pub layouts: &'ir Layouts,
    #[serde(skip)]
    pub needs: &'ir [(SymbolId, Vec<PortableNeed>)],
    #[serde(skip)]
    pub requirements: &'ir [(SymbolId, Vec<PortableNeed>)],
    #[serde(skip)]
    pub codec_needs: &'ir [(SymbolId, Vec<PortableType>)],
    pub identity_templates: &'ir [PortableTemplate],
    pub composed_identities: &'ir [IdentityEntry],
    pub crossing_closures: &'ir [SpanId],
    pub plain_values: &'ir [SpanId],
    pub closure_instances: &'ir [crate::host::web::workers::ClosureInstances],
    pub value_instances: &'ir [crate::host::web::workers::ValueInstances],
    pub units: Vec<ReachUnit>,
    pub capacity: CapacityReads,
    pub digests: Vec<(SymbolId, BodyDigest)>,
    /// Its own types bound to the main thread by what their fields hold.
    pub bound: Vec<SymbolId>,
}

/// The file the crate `key` is kept in: two crates of one name, of two versions, never share
/// one.
pub fn file_name(key: CrateKey) -> String {
    format!("lib-{:016x}.ir", key.0)
}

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
pub mod coercion;
pub mod constructor;
pub mod crossing;
pub mod decisions;
pub mod expression;
pub mod format;
pub mod generics;
pub mod host;
pub mod island;
pub mod item;
pub mod layout;
pub mod link;
pub mod need;
pub mod operator;
pub mod pattern;
pub mod reach;
pub mod references;
pub mod std_item;
pub mod symbol;
pub mod translation;
pub mod types;
pub mod walk;

use std::collections::BTreeMap;

use call::Proof;
use decisions::Decisions;
use item::Item;
use layout::Layouts;
use symbol::{CrateKey, Location, ModuleId, SpanId, SymbolId, SymbolTable};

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

/// How a program holds its integers. Every crate of a program holds them alike, and the runtime
/// holds them as `Exact` does, so a standard function's own integers cross where the program
/// holds them otherwise (`crossing`).
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum IntegerHolding {
    /// Widths to 32 bits, `isize` and `usize` as numbers, exact up to 2^53; 64 and 128 bits as
    /// bigints.
    #[default]
    Exact,
    /// `isize` and `usize` as bigints too (`integers = "bigint"`).
    Bigint,
    /// Every width as a number (`integers = "number-unchecked"`).
    Number,
}

impl IntegerHolding {
    /// The holding as a registry entry writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Bigint => "bigint",
            Self::Number => "number",
        }
    }

    /// Whether `int` is held otherwise than the runtime holds it, and so crosses at a call of a
    /// standard function whose own signature has it.
    pub const fn crosses(self, int: types::IntType) -> bool {
        use types::IntType;
        match int {
            IntType::Isize | IntType::Usize => matches!(self, Self::Bigint),
            IntType::I64 | IntType::U64 | IntType::I128 | IntType::U128 => {
                matches!(self, Self::Number)
            }
            IntType::I8
            | IntType::I16
            | IntType::I32
            | IntType::U8
            | IntType::U16
            | IntType::U32 => false,
        }
    }
}

/// What a published translation shares with the program that imports it: how values are held,
/// which cross between the two, and the runtime both import, which a program has one copy of.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Interface {
    pub integers: IntegerHolding,
    /// What generated code imports the runtime by, where it is not `@rydshift/mirror`.
    pub runtime: Option<String>,
}

/// What every crate of a program decides alike, since a value one makes is read by another, its
/// files name one another and the runtime, and the runtime is the program's.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Program {
    /// How integers are held.
    pub integers: IntegerHolding,
    /// How a module of the output names the modules it imports.
    pub imports: crate::translation::Imports,
    /// What generated code imports the runtime by, where it is not `@rydshift/mirror`.
    pub runtime: Option<String>,
    /// What a panic does: unwind as a thrown `RustPanic`, or end the process where it is.
    pub panics: crate::translation::Panics,
    /// What text is measured in.
    pub strings: crate::translation::Strings,
}

/// The family of the target a crate is compiled for, where what the standard library writes
/// depends on it: an `ExitCode`'s `Debug` is a Unix exit status on a Unix target.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetFamily {
    Unix,
    Other,
}

/// How hashbrown reads a group of a hash table's control bytes on the target the crate is
/// compiled for. A map whose hasher a program sees iterates in an order that follows it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TableGroup {
    /// SSE2 on x86, and LSX on LoongArch: sixteen bytes, matched exactly.
    Wide,
    /// NEON on little-endian AArch64: eight bytes, matched exactly.
    Neon,
    /// The generic implementation over a 64-bit word, which matches a tag by word arithmetic.
    Generic,
    /// The generic implementation over a 32-bit word.
    GenericNarrow,
}

/// A whole resolved crate.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Crate {
    pub name: String,
    pub key: CrateKey,
    /// Where the crate's generated code goes.
    pub origin: Origin,
    /// Where the island its generated code calls into is.
    pub island: island::home::IslandHome,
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
    /// The crates whose items the crate's code reaches.
    pub linked: Vec<Linked>,
    /// The items of the crate and of the crates it links.
    pub symbols: SymbolTable,
    /// The layouts its items need and hand on.
    pub layouts: Layouts,
}

impl Crate {
    /// The modules of the crates the crate links, then its own.
    pub fn all_modules(&self) -> impl Iterator<Item = &Module> {
        self.linked
            .iter()
            .flat_map(|linked| &linked.modules)
            .chain(&self.modules)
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
pub struct LinkedLocations(BTreeMap<CrateKey, Vec<Location>>);

impl LinkedLocations {
    /// Where `span` is in the source of the linked crate it belongs to.
    pub fn get(&self, span: SpanId) -> Option<&Location> {
        self.0.get(&span.krate)?.get(span.index)
    }
}

/// A crate another links: its modules, generated with it and named as it names them, and
/// where its generated code is.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Linked {
    pub key: CrateKey,
    pub name: String,
    pub origin: Origin,
    pub modules: Vec<Module>,
    /// Where each of its spans is in its source.
    pub spans: Vec<Location>,
    /// The layouts its items need and hand on.
    pub layouts: Layouts,
}

/// Where the generated code of a linked crate is.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Origin {
    /// The library of the package being built, at the root of the output.
    Package,
    /// A dependency generated in the build, in a directory of its own in the output.
    Dependency { directory: String },
    /// A dependency published as a package of the output language, imported by its name.
    Published { specifier: String },
}

/// One Rust module and the items declared directly in it.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Module {
    pub id: ModuleId,
    /// The module's path from the crate root; empty for the root.
    pub path: Vec<String>,
    pub items: Vec<Item>,
}

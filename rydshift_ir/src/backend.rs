//! What a back end is.
//!
//! A back end turns the Rydshift IR into code in one output language. `Codegen` is that job
//! for one module, spelled out: every kind of item, type, pattern, block, statement and
//! expression of the IR has a method that says what it becomes. `Backend` is the same for a
//! whole crate.
//!
//! A back end reads the IR and nothing else. Whatever is specific to its language (how a value
//! is represented, what its runtime library is called, how names are spelled) lives in the
//! back end and never in the IR.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::adt::Adt;
use crate::body::{Block, Statement};
use crate::expression::Expression;
use crate::item::{Constant, Function, Impl, Item, Trait, TypeAlias};
use crate::need::Need;
use crate::pattern::Pattern;
use crate::symbol::{SpanId, SymbolId};
use crate::translation::Declared;
use crate::types::Type;
use crate::{Crate, Module};

/// One generated source file.
pub struct OutputFile {
    /// Relative to the output directory.
    pub path: PathBuf,
    pub code: String,
}

/// Which items of a crate are generated.
#[derive(Clone, Copy, Debug)]
pub enum Items<'reached> {
    /// Every one: the crate is the package's.
    All,
    /// Those something generated reaches: the crate is a dependency.
    Reached(&'reached BTreeSet<SymbolId>),
}

impl Items<'_> {
    pub fn includes(self, symbol: SymbolId) -> bool {
        match self {
            Items::All => true,
            Items::Reached(reached) => reached.contains(&symbol),
        }
    }
}

/// Where a back end reports what it cannot generate.
pub trait Diagnostics {
    fn error(&self, span: SpanId, message: String);
    /// What is wrong at no place in the source: a step met what an earlier one never hands on.
    fn error_unplaced(&self, message: String);
    /// What the author may want to know, at `span`: nothing is wrong.
    fn note(&self, span: SpanId, message: String);
}

/// The code generator of one module of the IR, in one output language.
pub trait Codegen<'ir> {
    /// A whole generated module.
    type Output;
    /// What one item is in the output language.
    type ItemOutput;
    /// One expression.
    type ExprOutput;
    /// One type.
    type TypeOutput;
    /// A pattern matched against a value.
    type PatternOutput;
    /// The statements of a block, or of one statement.
    type BlockOutput;

    /// The module being generated.
    fn module(&self) -> &'ir Module;

    /// The module's code: its items in order, with whatever the language puts around them.
    fn generate_module(&self) -> Self::Output;

    /// Which of the module's items are generated.
    fn items(&self) -> Items<'_>;

    /// Every item of the module that is generated, in order.
    fn generate_items(&self) -> Vec<Self::ItemOutput> {
        self.module()
            .items
            .iter()
            .filter(|item| self.items().includes(item.symbol()))
            .map(|item| self.generate_item(item))
            .collect()
    }

    /// One item, by its kind.
    fn generate_item(&self, item: &'ir Item) -> Self::ItemOutput {
        match item {
            Item::Adt(adt) => self.generate_adt(adt),
            Item::TypeAlias(alias) => self.generate_type_alias(alias),
            Item::Constant(constant) => self.generate_constant(constant),
            Item::Function(function) => self.generate_function(function),
            Item::Trait(trait_item) => self.generate_trait(trait_item),
            Item::Impl(implementation) => self.generate_impl(implementation),
        }
    }

    /// A struct or an enum.
    fn generate_adt(&self, adt: &'ir Adt) -> Self::ItemOutput;

    fn generate_type_alias(&self, alias: &'ir TypeAlias) -> Self::ItemOutput;

    /// A `const` or a `static`.
    fn generate_constant(&self, constant: &'ir Constant) -> Self::ItemOutput;

    /// A free function.
    fn generate_function(&self, function: &'ir Function) -> Self::ItemOutput;

    /// A trait.
    fn generate_trait(&self, trait_item: &'ir Trait) -> Self::ItemOutput;

    /// An impl, inherent or of a trait.
    fn generate_impl(&self, implementation: &'ir Impl) -> Self::ItemOutput;

    fn compile_expr(&self, expression: &Expression) -> Self::ExprOutput;

    fn compile_type(&self, ty: &Type) -> Self::TypeOutput;

    /// Whether `value` matches `pattern`, binding what the pattern names when it does.
    fn compile_pattern(&self, pattern: &Pattern, value: Self::ExprOutput) -> Self::PatternOutput;

    /// A block run for its effects.
    fn compile_block(&self, block: &Block) -> Self::BlockOutput;

    fn compile_statement(&self, statement: &Statement) -> Self::BlockOutput;
}

/// What a back end's language has an exact form for, and what the back end does with the
/// rest. The crate is classified against this before any of it is resolved.
pub struct Capabilities {
    /// The back end's name, by which a registry entry names the back end its translation is of.
    pub name: String,
    /// The conventions its code is named and called by. A published translation is imported
    /// only by code generated by the same ones.
    pub conventions: u32,
    /// The needs the language expresses itself.
    pub expresses: BTreeSet<Need>,
    pub islands: IslandSupport,
    /// The decisions of how its output is written, which the driver reads from every scope
    /// beside its own.
    pub decisions: Vec<Declared>,
}

/// How a back end runs what its language cannot express.
pub enum IslandSupport {
    /// It sets such code aside when asked, and the build did not ask.
    OptIn(OptInHint),
    /// It sets such code aside, to be compiled by rustc and hosted by its runtime.
    Enabled(IslandHost),
}

/// What hosts a back end's islands.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IslandHost {
    /// What rustc compiles an island for.
    pub target: IslandTarget,
    /// What rustc compiles an island that runs threads for: one whose memory every thread
    /// shares.
    pub threaded: IslandTarget,
    /// Everything the back end's runtime gives an island that asks for it. An island that
    /// takes anything else cannot be loaded.
    pub provides: Vec<HostImport>,
}

/// Something an island takes from whatever hosts it, as the island names it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(deny_unknown_fields)]
pub struct HostImport {
    pub module: String,
    pub name: String,
}

/// What a back end says about a need it could set aside when the build has not opted in.
pub struct OptInHint {
    /// The error for one need.
    pub error: fn(Need) -> String,
    /// How to opt in.
    pub help: &'static str,
}

/// What rustc compiles an island for.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum IslandTarget {
    Wasm32Wasip1,
    /// The same, with threads: atomics, and a memory every thread shares.
    Wasm32Wasip1Threads,
}

impl IslandTarget {
    /// The target as rustc names it.
    pub fn triple(self) -> &'static str {
        match self {
            IslandTarget::Wasm32Wasip1 => "wasm32-wasip1",
            IslandTarget::Wasm32Wasip1Threads => "wasm32-wasip1-threads",
        }
    }

    /// How many bits a pointer is in an island compiled for the target.
    pub fn pointer_width(self) -> u32 {
        match self {
            IslandTarget::Wasm32Wasip1 | IslandTarget::Wasm32Wasip1Threads => 32,
        }
    }

    /// The target of one island that holds what islands compiled for `self` and for `other`
    /// hold: one with threads when either has them.
    pub fn joined(self, other: IslandTarget) -> IslandTarget {
        match (self, other) {
            (IslandTarget::Wasm32Wasip1, IslandTarget::Wasm32Wasip1) => IslandTarget::Wasm32Wasip1,
            (IslandTarget::Wasm32Wasip1Threads, _) | (_, IslandTarget::Wasm32Wasip1Threads) => {
                IslandTarget::Wasm32Wasip1Threads
            }
        }
    }
}

/// An output language: a resolved crate in, source files out.
pub trait Backend {
    fn capabilities(&self) -> Capabilities;

    /// Where the island of `krate` goes, relative to the output directory. Asked only for a
    /// crate that has one.
    fn island_file(&self, krate: &Crate) -> PathBuf;

    /// The files of `items` of `krate`, which the back end may lower as it generates. A module
    /// none of whose items is generated has none.
    fn generate_crate(
        &self,
        krate: Crate,
        diagnostics: &dyn Diagnostics,
        items: Items<'_>,
    ) -> Vec<OutputFile>;
}

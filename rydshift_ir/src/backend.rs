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
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::adt::Adt;
use crate::body::{Block, Statement};
use crate::expression::Expression;
use crate::island::manifest::Manifest;
use crate::item::{Constant, Function, Impl, Item, Trait, TypeAlias};
use crate::need::Need;
use crate::pattern::Pattern;
use crate::symbol::{SpanId, SymbolId};
use crate::translation::Declared;
use crate::types::Type;
use crate::{Crate, Module};

/// One generated source file.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct OutputFile {
    /// Relative to the output directory.
    pub path: PathBuf,
    pub code: String,
}

/// Which items of a crate are generated.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Items {
    /// Every one: the crate is the package's.
    All,
    /// Those something generated reaches: the crate is a dependency.
    Reached(BTreeSet<SymbolId>),
}

impl Items {
    pub fn includes(&self, symbol: SymbolId) -> bool {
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
    fn items(&self) -> &Items;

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
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    /// The back end's name, by which a build and a registry entry name it.
    pub name: String,
    /// Its version.
    pub version: String,
    /// The version of `rydshift_ir` it was built against: the driver runs only one of its own.
    pub ir_version: String,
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
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum IslandSupport {
    /// It sets such code aside when asked, and the build did not ask.
    OptIn(OptInHint),
    /// It sets such code aside, to be compiled by rustc and hosted by its runtime.
    Enabled(Box<IslandHost>),
}

/// What hosts a back end's islands: what rustc compiles them for, and how.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct IslandHost {
    /// What rustc compiles an island for.
    pub target: IslandTarget,
    /// What rustc compiles an island that runs threads for: one whose memory every thread
    /// shares.
    pub threaded: IslandTarget,
}

/// What a back end says about a need it could set aside when the build has not opted in.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct OptInHint {
    /// The error for one need, which names it where it says `{need}`.
    pub error: String,
    /// How to opt in.
    pub help: String,
}

/// Where the error of an opt-in hint names the need.
const NEED: &str = "{need}";

impl OptInHint {
    /// The error for `need`.
    pub fn error(&self, need: Need) -> String {
        self.error.replace(NEED, need.plural())
    }
}

/// A target rustc compiles islands for, and how it compiles one.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct IslandTarget {
    /// The target as rustc names it.
    pub triple: String,
    /// How many bits a pointer is on it, which the driver holds to what rustc says.
    pub pointer_width: u32,
    /// Whether the standard library is compiled for the island, with the runtime of the build's
    /// panic strategy: one whose own standard library aborts on a panic cannot unwind otherwise.
    pub build_std: bool,
    /// How the island of a library is built.
    pub library: IslandArtifact,
    /// How the island of a binary is built: the program's.
    pub binary: IslandArtifact,
}

/// How rustc makes one island of a crate, and where cargo writes it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct IslandArtifact {
    /// What rustc makes of the crate, where it is not what its target is: a binary is an
    /// executable.
    pub crate_type: Option<CrateType>,
    /// What rustc compiles the crate itself with besides, the crates it depends on not.
    pub flags: Vec<String>,
    /// The name of the file cargo writes, around the crate's own: `lib` and `.a` for a static
    /// library on Unix.
    pub prefix: String,
    pub suffix: String,
}

impl IslandArtifact {
    /// The file cargo writes the island of the crate or the binary `name` to.
    pub fn file_name(&self, name: &str) -> String {
        format!("{}{name}{}", self.prefix, self.suffix)
    }
}

/// What rustc makes of a library for an island.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CrateType {
    /// A library to load at run time, as the host loads a WebAssembly module.
    Cdylib,
    /// A library to link into the program.
    Staticlib,
}

impl CrateType {
    /// The crate type as rustc names it.
    pub const fn as_str(self) -> &'static str {
        match self {
            CrateType::Cdylib => "cdylib",
            CrateType::Staticlib => "staticlib",
        }
    }
}

/// An island rustc built, which the back end checks before it is put beside the generated code.
pub struct BuiltIsland<'built> {
    /// Where cargo wrote it, and what it wrote.
    pub path: &'built Path,
    pub bytes: &'built [u8],
    /// The manifests of the crates it holds, the crate it is built for last.
    pub held: &'built [&'built Manifest],
    /// What it was compiled for.
    pub target: &'built IslandTarget,
}

/// A library packaged to publish.
pub struct Package<'package> {
    /// Its name in the output language's registry.
    pub name: &'package str,
    pub version: &'package str,
    /// The files generated for it, relative to the package.
    pub files: &'package [PathBuf],
}

/// What a back end writes beside a package's code to describe it to its registry, and what code
/// imports it by unless the build says otherwise.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Described {
    pub files: Vec<OutputFile>,
    pub specifier: String,
}

/// What a back end generated of a crate.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct GeneratedCrate {
    /// The files of the items generated. A module none of whose items is generated has none.
    pub files: Vec<OutputFile>,
    /// Where the island of the crate goes, relative to the output directory, when it has one.
    pub island_file: PathBuf,
}

/// An output language: a resolved crate in, source files out. A back end in another process is
/// one of these to the driver, so each can fail as that process can.
pub trait Backend {
    fn capabilities(&self) -> Result<Capabilities, String>;

    /// The files of `items` of `krate`, which the back end may lower as it generates.
    fn generate_crate(
        &self,
        krate: Crate,
        diagnostics: &dyn Diagnostics,
        items: &Items,
    ) -> Result<GeneratedCrate, String>;

    /// What is wrong with `island`, when it is not the one its manifests ask for or its host
    /// cannot load it.
    fn check_island(&self, island: &BuiltIsland<'_>) -> Result<(), String>;

    /// What describes `package` to the output language's registry.
    fn package(&self, package: &Package<'_>) -> Result<Described, String>;
}

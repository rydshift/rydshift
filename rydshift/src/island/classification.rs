//! What classification learns about a crate before any of it is resolved.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use super::manifest::{LayoutFact, Position};
use crate::ir::island::IslandSignature;
use crate::ir::need::NeedSite;
use crate::ir::symbol::{ModuleId, SymbolId};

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
    /// The layout of every type the crate asks the layout of.
    pub layouts: Vec<LayoutFact>,
    pub session: Session,
}

/// How the crate was compiled when it was analysed. An island is the same program only when
/// it is compiled the same way.
#[derive(Default, Clone, PartialEq, Eq, Debug)]
pub struct Session {
    /// The source file of the crate's root module, when it is a file that can be found.
    pub root: Option<PathBuf>,
    /// How many bits a pointer is.
    pub pointer_width: u32,
    pub overflow_checks: bool,
    pub debug_assertions: bool,
}

/// What an item would be as an island.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    /// What it takes and gives.
    pub signature: IslandSignature,
    pub home: Home,
}

/// Where the export of an island function is written: at the end of the module the function
/// is declared in, which is the one place that can name it whatever its visibility.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Home {
    /// The source file the module is written in, as it is found on disk.
    pub file: PathBuf,
    /// Where in the file the module ends.
    pub position: Position,
    /// The function as its module names it.
    pub function: String,
    pub safety: Safety,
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
    Method,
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
    /// It asks where it was called from, and the export is nowhere in the program.
    TrackCaller,
    Parameter {
        name: String,
        ty: String,
    },
    Output {
        ty: String,
    },
    /// A value as wide as a pointer, where the island's pointers are not as wide as the ones
    /// the crate was analysed with.
    Width {
        ty: String,
        analysed: u32,
        island: u32,
    },
}

impl fmt::Display for CannotCross {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CannotCross::NotAFunction => formatter.write_str("it is not a function"),
            CannotCross::Method => formatter.write_str("it is a method"),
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
            CannotCross::TrackCaller => formatter.write_str("it is `#[track_caller]`"),
            CannotCross::Parameter { name, ty } => {
                write!(formatter, "its parameter `{name}` is a `{ty}`")
            }
            CannotCross::Output { ty } => write!(formatter, "it returns a `{ty}`"),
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

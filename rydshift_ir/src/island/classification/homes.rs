//! Where what is written for an island goes, and how it names what it reaches.

use std::path::PathBuf;

use crate::island::manifest::Position;

/// The end of a module, as a place in a source file: where something is written that must
/// be able to name what the module declares, whatever its visibility.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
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

/// Whether calling a function takes an `unsafe` block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Safety {
    Safe,
    Unsafe,
}

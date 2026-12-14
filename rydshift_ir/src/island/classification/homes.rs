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

/// A name the crate's root gives one of its types that the module an export is written into cannot
/// reach.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Alias {
    pub name: String,
    /// The type, as its module names it.
    pub item: String,
    /// What it is generic over, as a declaration and as arguments, each between angle brackets
    /// where there is any.
    pub parameters: String,
    pub arguments: String,
    /// The end of the module that declares it.
    pub declared: Place,
    /// The end of each module outside that one, the crate's root last, with its name for the
    /// module inside it.
    pub through: Vec<(Place, String)>,
}

impl Alias {
    /// What gives the name: the type's own module declares it, and each module outside that
    /// hands it on.
    pub fn written(&self) -> Vec<(&Place, String)> {
        let Alias {
            name,
            item,
            parameters,
            arguments,
            declared,
            through,
        } = self;
        std::iter::once((
            declared,
            format!(" pub(crate) type {name}{parameters} = {item}{arguments}; "),
        ))
        .chain(
            through
                .iter()
                .map(|(place, inner)| (place, format!(" pub(crate) use self::{inner}::{name}; "))),
        )
        .collect()
    }
}

/// Whether calling a function takes an `unsafe` block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Safety {
    Safe,
    Unsafe,
}

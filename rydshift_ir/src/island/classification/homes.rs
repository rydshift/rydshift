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

/// The modules around one whose source is another module's too, out to the nearest whose source
/// is its own, each by its end and its name for the module inside it. What the copied module
/// exports is declared there with no name, as every copy declares it, and handed out through
/// these to the last, which names it. Empty for a module whose source is its own.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Debug,
)]
pub struct Relay(pub Vec<(Place, String)>);

/// Where the export of an island function is written, and how it names the function.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Home {
    /// The end of the module the function is declared in.
    pub place: Place,
    pub relay: Relay,
    /// The function as what is written there names it: through the module for a function
    /// of the module, and through its impl for a method.
    pub function: String,
    pub safety: Safety,
    pub located: Located,
}

/// Where a panic of the function is reported to have begun.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Located {
    /// Where it began, in the function or past it.
    Own,
    /// Where it was called from, as `#[track_caller]` says: the export calls it, so the program
    /// raises a panic located at that call where it called the export.
    Caller,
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

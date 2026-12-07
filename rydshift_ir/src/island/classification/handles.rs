//! The types whose values stay in an island, held by handles.

use super::homes::Place;
use crate::adt::Pointer;

/// A struct, an enum or a union whose values stay in an island: the host holds each by a
/// handle, and the island drops it when the host lets go.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HandleType {
    /// The type as its module names it.
    pub name: String,
    /// Where the handle's release export is hosted.
    pub hosting: HandleHosting,
    /// Whether code outside the crate can name the type.
    pub exposed: bool,
    /// Whether the type is `Copy`: each copy the host makes is a value of its own, copied in the
    /// island.
    pub copied: bool,
    /// How a pointer reaches a value of the type, and so what its handle holds.
    pub pointer: Pointer,
}

/// Where the release export for a type whose values stay in an island lives.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum HandleHosting {
    /// The type belongs to this crate, so its release export is written beside it, naming the
    /// type with each of the `lifetimes` it is generic over elided.
    Local { place: Place, lifetimes: usize },
    /// The type belongs to a linked crate, whose island manifest already owns its release
    /// export, and its copy export where it is `Copy`. A type no island function gives to
    /// translated code has neither.
    Dependency {
        release: Option<String>,
        copy: Option<String>,
    },
}

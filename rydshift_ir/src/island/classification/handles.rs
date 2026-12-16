//! The types whose values stay in an island, held by handles.

use super::homes::{Place, Relay};
use crate::adt::Pointer;

/// Whether the values a type whose values stay in an island holds by handles are laid out and
/// dropped alike at every instance of it, or each instance's values as its own, as a type
/// generic over what it holds lays them out.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Instances {
    Alike,
    Each,
}

/// Where a value given to the host records the instance of its type it is: nowhere, where every
/// instance is alike, or in the wire of the crate that declares the type, which its drop and copy
/// exports read, this crate's where it names none.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum InstanceRecord {
    Unrecorded,
    Wire(Option<String>),
}

impl InstanceRecord {
    /// Whether the type's instances are alike or each its own.
    pub fn instances(&self) -> Instances {
        match self {
            InstanceRecord::Unrecorded => Instances::Alike,
            InstanceRecord::Wire(_) => Instances::Each,
        }
    }
}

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
    /// Where each value given records its instance.
    pub instances: InstanceRecord,
}

/// Where the release export for a type whose values stay in an island lives.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum HandleHosting {
    /// The type belongs to this crate, so its release export is written beside it, naming the
    /// type with each of the `lifetimes` it is generic over elided.
    Local {
        place: Place,
        relay: Relay,
        lifetimes: usize,
    },
    /// The type belongs to a linked crate, whose island manifest already owns its release
    /// export, and its copy export where it is `Copy`. A type no island function gives to
    /// translated code has neither.
    Dependency {
        release: Option<String>,
        copy: Option<String>,
    },
}

//! The exports that drop and copy the values of a type that stays in the island, which the host
//! holds by a handle.

use super::super::classification::handles::Instances;
use super::relays::{Declaring, Signature};
use super::{SUPPORT_MODULE, WIRE_MODULE};
use crate::adt::Pointer;

/// A type whose values stay in the island, and the export that drops one the host lets go.
pub struct Released<'island> {
    pub export: &'island str,
    /// The name of the function that is exported, which is unique in its module.
    pub function: String,
    /// The type as its module names it.
    pub name: &'island str,
    /// How many lifetimes the type is generic over.
    pub lifetimes: usize,
    /// The export that copies a value of the type, which is `Copy`.
    pub copied: Option<Copied<'island>>,
    /// How a pointer reaches a value of the type: the host hands back the metadata of a wide
    /// one beside the address.
    pub pointer: Pointer,
    /// Whether each value records its instance, which its drop and its copy go through.
    pub instances: Instances,
}

/// The export that copies a value of a type that is `Copy` into a box of its own.
pub struct Copied<'island> {
    pub export: &'island str,
    /// The name of the function that is exported, which is unique in its module.
    pub function: String,
}

/// The export that drops a value of the type `released` names, which the host held by a
/// handle and lets go. A destructor that panics unwinds inside the island, like any.
pub(super) fn release_export(released: &Released<'_>, declaring: &Declaring) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let beside = declaring.beside();
    // A lifetime is elided, not left out: a crate may deny paths that hide one.
    let lifetimes = if released.lifetimes == 0 {
        String::new()
    } else {
        format!("<{}>", vec!["'_"; released.lifetimes].join(", "))
    };
    let (params, placed, extent) = match released.pointer {
        Pointer::Thin => (
            vec!["address: usize".to_owned()],
            format!("{wire}::handle::Placed::at({wire}::handle::Address(address))"),
            "0",
        ),
        Pointer::Wide => (
            vec!["address: usize".to_owned(), "extent: usize".to_owned()],
            format!("{wire}::handle::Placed::of_words(address, extent)"),
            "extent",
        ),
    };
    // A value of a type each instance of which lays out its own is dropped as its record says.
    let (released_value, copied_value) = match released.instances {
        Instances::Alike => (
            format!(
                "{wire}::handle::release_placed::<{beside}{name}{lifetimes}>({placed})",
                name = released.name
            ),
            format!(
                "{wire}::handle::give(*{wire}::handle::borrow::<{beside}{name}{lifetimes}>({wire}::handle::Address(address)))",
                name = released.name
            ),
        ),
        Instances::Each => (
            format!("{wire}::handle::release_instanced(address, {extent})"),
            format!("{wire}::handle::copy_instanced({wire}::handle::Address(address))"),
        ),
    };
    let release = declaring.function(
        Signature {
            export: released.export.to_owned(),
            visibility: "pub ",
            abi: "extern \"C\" ",
            function: released.function.clone(),
            params,
            output: String::new(),
        },
        &format!("{{ crate::{SUPPORT_MODULE}::guarded(|| unsafe {{ {released_value} }}) }}"),
    );
    let Some(copied) = &released.copied else {
        return release;
    };
    // A copy is the value's bytes in a box of their own; making one runs nothing that panics.
    // It keeps what the value it copies keeps.
    let copy = declaring.function(
        Signature {
            export: copied.export.to_owned(),
            visibility: "pub ",
            abi: "extern \"C\" ",
            function: copied.function.clone(),
            params: vec!["address: usize".to_owned()],
            output: " -> usize".to_owned(),
        },
        &format!(
            "{{ crate::{SUPPORT_MODULE}::guarded(|| {{ let _kept = {wire}::kept::Frame::enter(); unsafe {{ {copied_value} }}.0 }}) }}"
        ),
    );
    format!("{release} {copy}")
}

//! The payloads of `io::Error` that cross as their values: for each struct or enum of the crate's
//! that both sides hold, how the island reads, gives back and lets go of one, written beside its
//! codec and exported by a name its identity makes, and the crate's table of them, which declares
//! each by that name: the module of a type may be one no path from the root reaches.

use super::super::classification::records::Record;
use super::WIRE_MODULE;
use super::relays::{Declaring, Signature};
use crate::call::TypeIdentity;

/// The module of the table every crate the island holds has, which the codec reads.
const PAYLOADS_MODULE: &str = "__rydshift_payloads";

/// What each of a payload's functions is called by, the same where it is written and declared.
const FUNCTIONS: [&str; 4] = ["is", "decode", "give", "forget"];

/// The name the function `function` of the payload of identity `identity` is exported by.
fn exported(identity: TypeIdentity, function: &str) -> String {
    format!("__rydshift_payload_{identity}_{function}")
}

/// How the island reads, gives back and lets go of a payload of `record`'s type, whose identity
/// is `identity`: a module beside the type's codec, as `record.name` names the type from there.
pub fn payload_module(record: &Record, identity: TypeIdentity, declaring: &Declaring) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let ty = &record.name;
    let boxed = format!("{wire}::payload::Boxed");
    let core = "crate::__rydshift_extern_core";
    let declared = |function: &str, params: &[String], output: String, body: String| {
        declaring.function(
            Signature {
                export: exported(identity, function),
                visibility: "",
                abi: "",
                function: function.to_owned(),
                params: params.to_vec(),
                output,
            },
            &body,
        )
    };
    let functions = [
        declared(
            "is",
            &["payload: &(dyn crate::__rydshift_extern_std::error::Error + 'static)".to_owned()],
            " -> bool".to_owned(),
            format!("{{ payload.is::<{ty}>() }}"),
        ),
        declared(
            "decode",
            &[format!("input: &mut {wire}::Input<'_>")],
            format!(" -> {core}::result::Result<{boxed}, {wire}::Malformed>"),
            format!(
                "{{ {core}::result::Result::Ok(crate::__rydshift_extern_std::boxed::Box::new(<{ty} as {wire}::Decode>::decode(input)?)) }}"
            ),
        ),
        declared(
            "give",
            &[
                format!("payload: {boxed}"),
                "output: &mut crate::__rydshift_extern_std::vec::Vec<u8>".to_owned(),
            ],
            format!(
                " -> {core}::result::Result<{core}::result::Result<(), {wire}::TooLong>, {boxed}>"
            ),
            format!(
                "{{ payload.downcast::<{ty}>().map(|value| {wire}::Give::give(*value, output)) }}"
            ),
        ),
        declared(
            "forget",
            &[format!("payload: {boxed}")],
            format!(" -> {core}::result::Result<(), {boxed}>"),
            format!("{{ payload.downcast::<{ty}>().map(|value| {wire}::Forget::forget(*value)) }}"),
        ),
    ];
    let (opened, closed) = declaring.opened(&format!("__rydshift_payload_{identity}"));
    format!("{opened}{} {closed}", functions.join(" "))
}

/// The table of the payloads of the types `identities` name, which a crate's root holds: empty in
/// a crate whose codec is written into it for another's island.
pub fn payloads_module(identities: &[TypeIdentity]) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let boxed = format!("{wire}::payload::Boxed");
    let declared: String = identities
        .iter()
        .enumerate()
        .map(|(index, identity)| {
            let [is, decode, give, forget] =
                FUNCTIONS.map(|function| exported(*identity, function));
            format!(
                "#[link_name = \"{is}\"] safe fn is{index}(payload: &(dyn crate::__rydshift_extern_std::error::Error + 'static)) -> bool; \
                 #[link_name = \"{decode}\"] safe fn decode{index}(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<{boxed}, {wire}::Malformed>; \
                 #[link_name = \"{give}\"] safe fn give{index}(payload: {boxed}, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong>, {boxed}>; \
                 #[link_name = \"{forget}\"] safe fn forget{index}(payload: {boxed}) -> crate::__rydshift_extern_core::result::Result<(), {boxed}>; "
            )
        })
        .collect();
    let listed: String = identities
        .iter()
        .enumerate()
        .map(|(index, identity)| {
            format!(
                "{wire}::payload::Payload {{ identity: \"{identity}\", is: is{index}, decode: decode{index}, give: give{index}, forget: forget{index} }}, "
            )
        })
        .collect();
    let declarations = if identities.is_empty() {
        String::new()
    } else {
        format!("unsafe extern \"Rust\" {{ {declared}}} ")
    };
    format!(
        "#[doc(hidden)] pub mod {PAYLOADS_MODULE} {{ {declarations}pub static PAYLOADS: &[{wire}::payload::Payload] = &[{listed}]; }}"
    )
}

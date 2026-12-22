//! The island's half of the codec of a type that crosses a crate, written and read through another
//! crate's: a linked type only its own crate can build, through that crate's codec, and a type of
//! the crate that a linked crate's type holds, which that crate's codec reaches through this one's.

use super::super::classification::records::{
    Celled, Record, RecordCodec, RecordCrossing, RecordParameter,
};
use super::WIRE_MODULE;
use super::lent::{kept_referred, read_lending};
use super::records::generics;
use super::rooted::extern_root;
use super::wide::wide_codec;
use crate::adt::Pointer;

/// The codec of the linked crate `krate`.
pub(super) fn host_wire(krate: &str) -> String {
    format!("{}::{WIRE_MODULE}", extern_root(krate))
}

/// Has the codec `to` hold the homes `leaving` found left in what the codec `from` read.
pub(super) fn homes_left((to, from): (&str, &str)) -> String {
    if to == from {
        return String::new();
    }
    format!(
        "for home in leaving.left() {{ {to}::homes::leave(unsafe {{ {to}::homes::Home::from_parts({from}::homes::Home::into_parts(home)) }}); }}"
    )
}

/// The impls of the codec `to` for a record's type, each written through the codec `from`: those
/// that give a value where it `gives`, and those that read one, lend it and let go of it
/// where it `lends`.
pub(super) fn bridged_impls(
    record: &Record,
    (to, from): (&str, &str),
    gives: bool,
    lends: bool,
) -> String {
    if let RecordCodec::Kept {
        pointer: Pointer::Wide,
        ..
    } = record.codec
    {
        return wide_codec(record, (to, from));
    }
    let mut source = String::new();
    if gives {
        let (encoding, encoded, required) = generics(record, &format!("{from}::Encode"));
        source.push_str(&format!(
            "impl{encoding} {to}::Encode for {encoded}{required} {{ fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {to}::TooLong> {{ {from}::Encode::encode(self, output).map_err(|too_long| {to}::TooLong(too_long.0)) }} }} "
        ));
        let (giving, given, required) = generics(record, &format!("{from}::Give"));
        source.push_str(&format!(
            "impl{giving} {to}::Give for {given}{required} {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {to}::TooLong> {{ {from}::Give::give(self, output).map_err(|too_long| {to}::TooLong(too_long.0)) }} }} "
        ));
    }
    if lends {
        let homes = homes_left((to, from));
        let keeps = matches!(record.codec, RecordCodec::Kept { .. });
        let referred = if keeps {
            kept_referred((to, from))
        } else {
            String::new()
        };
        let (decoding, decoded, required) = generics(record, &format!("{from}::Decode"));
        source.push_str(&format!(
            "impl{decoding} {to}::Decode for {decoded}{required} {{ fn decode(input: &mut {to}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {to}::Malformed> {{ let leaving = {from}::homes::Leaving::begin(); let mut bridged = {from}::Input::continued(input.rest(), input.handed()); let value = <Self as {from}::Decode>::decode(&mut bridged).map_err(|malformed| {{ let (kind, detail) = malformed.parts(); {to}::Malformed::from_parts(kind, detail) }})?; *input = {to}::Input::continued(bridged.rest(), input.handed()); {homes} crate::__rydshift_extern_core::result::Result::Ok(value) }}{referred} }} "
        ));
        let (forgetting, forgotten, required) = generics(record, &format!("{from}::Forget"));
        source.push_str(&format!(
            "impl{forgetting} {to}::Forget for {forgotten}{required} {{ fn forget(self) {{ {from}::Forget::forget(self) }} }} "
        ));
        source.push_str(&read_lending(record, (to, from), keeps));
    }
    source
}

/// The impls of the codec of each crate that reaches a record's type through a type of its own
/// that holds it, by the record's codec. A value lent for what it borrows is in no such type.
pub(super) fn relayed_impls(record: &Record) -> String {
    let (lifetimes, gives, lends) = match record.codec {
        RecordCodec::Kept { lifetimes, .. } => (lifetimes, true, true),
        RecordCodec::Fields {
            crossing:
                RecordCrossing::Borrowing {
                    lifetimes,
                    ways,
                    cells: Celled::Never,
                },
            ..
        } => (lifetimes, ways.gives(), false),
        // A cell holding one reads and writes it whole.
        RecordCodec::Fields {
            crossing:
                RecordCrossing::Borrowing {
                    lifetimes,
                    cells: Celled::Held,
                    ..
                },
            ..
        } => (lifetimes, true, true),
        RecordCodec::Fields {
            crossing: RecordCrossing::Bytes { ways },
            ..
        }
        | RecordCodec::Bridged { ways, .. } => (0, ways.gives(), ways.lends()),
    };
    let mut relayed = record.clone();
    for parameter in &mut relayed.parameters {
        if let RecordParameter::Type { read, .. } = parameter {
            *read = false;
        }
    }
    if relayed.parameters.is_empty() {
        if lifetimes > 0 {
            relayed.name = format!("{}<{}>", record.name, vec!["'_"; lifetimes].join(", "));
        }
    } else {
        // Whatever it is generic over, it crosses where its own codec takes it.
        relayed.through = Vec::new();
        let (_, named, _) = generics(&relayed, "");
        relayed.through = vec![named];
    }
    let own = format!("crate::{WIRE_MODULE}");
    record
        .relays
        .iter()
        .map(|krate| bridged_impls(&relayed, (&host_wire(krate), &own), gives, lends))
        .collect()
}

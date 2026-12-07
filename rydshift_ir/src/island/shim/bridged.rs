//! The island's half of the codec of a linked type only its own crate can build, written and read
//! through that crate's codec.

use super::super::classification::records::Record;
use super::WIRE_MODULE;
use super::records::{KeyBounds, READ_KEYS, UNKEYED, generics};
use super::rooted::{extern_crate_of, extern_root};

/// The path of the codec of the crate whose type `record` names, as `rooted` writes it: a type
/// the writing crate declares is its own codec's.
pub(super) fn host_wire(record: &Record) -> String {
    match extern_crate_of(&record.name) {
        Some(krate) => format!("{}::{WIRE_MODULE}", extern_root(krate)),
        None => format!("crate::{WIRE_MODULE}"),
    }
}

/// The island's half of the codec of a linked type that only its crate can build, writing a
/// value as that crate's codec does.
pub(super) fn bridged_encoding(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let host = host_wire(record);
    let (encoding, encoded, required) = generics(record, &format!("{host}::Encode"), UNKEYED);
    format!(
        "impl{encoding} {wire}::Encode for {encoded}{required} {{ fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {host}::Encode::encode(self, output).map_err(|too_long| {wire}::TooLong(too_long.0)) }} }}"
    )
}

/// The island's half of the codec of a linked type that only its crate can build, giving a
/// value back as that crate's codec does.
pub(super) fn bridged_giving(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let host = host_wire(record);
    let encoded = format!(" + {host}::Encode");
    let (giving, given, required) =
        generics(record, &format!("{host}::Give"), KeyBounds::alike(&encoded));
    format!(
        "impl{giving} {wire}::Give for {given}{required} {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {host}::Give::give(self, output).map_err(|too_long| {wire}::TooLong(too_long.0)) }} }}"
    )
}

/// How the island lets go of a copy of a linked type that only its crate can build, as that
/// crate's codec does.
pub(super) fn bridged_forgetting(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let host = host_wire(record);
    let (forgetting, forgotten, required) = generics(record, &format!("{host}::Forget"), UNKEYED);
    format!(
        "impl{forgetting} {wire}::Forget for {forgotten}{required} {{ fn forget(self) {{ {host}::Forget::forget(self) }} }}"
    )
}

/// The island's half of the codec of a linked type that only its crate can build, reading a
/// value as that crate's codec does from what is left of the input.
pub(super) fn bridged_decoding(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let host = host_wire(record);
    let (decoding, decoded, required) = generics(record, &format!("{host}::Decode"), READ_KEYS);
    format!(
        "impl{decoding} {wire}::Decode for {decoded}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ let mut bridged = {host}::Input::new(input.rest()); let value = <Self as {host}::Decode>::decode(&mut bridged).map_err(|malformed| {{ let (kind, detail) = malformed.parts(); {wire}::Malformed::from_parts(kind, detail) }})?; *input = {wire}::Input::new(bridged.rest()); crate::__rydshift_extern_core::result::Result::Ok(value) }} }}"
    )
}

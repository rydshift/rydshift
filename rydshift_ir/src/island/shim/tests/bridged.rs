//! The codec of a type only its own crate can build, which crosses through that crate's codec,
//! and of a type that holds one.

use std::collections::BTreeSet;

use super::super::codecs_module;
use super::{place, record};
use crate::island::classification::records::{
    Fields, Record, RecordCodec, RecordCrossing, RecordParameter, RecordShape, Ways,
};

#[test]
fn a_linked_type_only_its_crate_can_build_crosses_through_that_crates_codec() {
    let error = Record {
        relay: Default::default(),
        name: "crate::__rydshift_extern_parser::Error".to_owned(),
        parameters: Vec::new(),
        bounds: Vec::new(),
        through: Vec::new(),
        relays: BTreeSet::new(),
        run_lived: BTreeSet::new(),
        lasting: false,
        place: place(),
        codec: RecordCodec::Bridged {
            host: "parser".to_owned(),
            ways: Ways::Both,
        },
        uses: BTreeSet::new(),
    };
    let wire = "crate::__rydshift_wire";
    let host = "crate::__rydshift_extern_parser::__rydshift_wire";
    assert_eq!(
        codecs_module(&[&error]),
        format!(
            "mod __rydshift_codecs {{ impl {wire}::Encode for crate::__rydshift_extern_parser::Error {{ fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {host}::Encode::encode(self, output).map_err(|too_long| {wire}::TooLong(too_long.0)) }} }} impl {wire}::Give for crate::__rydshift_extern_parser::Error {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {host}::Give::give(self, output).map_err(|too_long| {wire}::TooLong(too_long.0)) }} }} impl {wire}::Decode for crate::__rydshift_extern_parser::Error {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ let leaving = {host}::homes::Leaving::begin(); let mut bridged = {host}::Input::continued(input.rest(), input.handed()); let value = <Self as {host}::Decode>::decode(&mut bridged).map_err(|malformed| {{ let (kind, detail) = malformed.parts(); {wire}::Malformed::from_parts(kind, detail) }})?; *input = {wire}::Input::continued(bridged.rest(), input.handed()); for home in leaving.left() {{ {wire}::homes::leave(unsafe {{ {wire}::homes::Home::from_parts({host}::homes::Home::into_parts(home)) }}); }} crate::__rydshift_extern_core::result::Result::Ok(value) }} }} impl {wire}::Forget for crate::__rydshift_extern_parser::Error {{ fn forget(self) {{ {host}::Forget::forget(self) }} }} impl<'held> {wire}::lend::Lent<'held> for crate::__rydshift_extern_parser::Error {{ fn lend(input: &mut {wire}::Input<'_>, _held: &'held {wire}::lend::Held) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ <Self as {wire}::Decode>::decode(input) }} }} }}"
        )
    );
}

#[test]
fn a_linked_type_only_its_crate_can_build_generic_over_types_requires_that_crates_codec_of_itself()
{
    let listed = Record {
        relay: Default::default(),
        name: "crate::__rydshift_extern_syn::punctuated::Punctuated".to_owned(),
        parameters: vec![
            RecordParameter::Type {
                name: "T".to_owned(),
                sized: true,
                read: false,
            },
            RecordParameter::Type {
                name: "P".to_owned(),
                sized: true,
                read: false,
            },
        ],
        bounds: Vec::new(),
        through: vec!["crate::__rydshift_extern_syn::punctuated::Punctuated<T, P>".to_owned()],
        relays: BTreeSet::new(),
        run_lived: BTreeSet::new(),
        lasting: false,
        place: place(),
        codec: RecordCodec::Bridged {
            host: "syn".to_owned(),
            ways: Ways::Lent,
        },
        uses: BTreeSet::new(),
    };
    let written = codecs_module(&[&listed]);
    let host = "crate::__rydshift_extern_syn::__rydshift_wire";
    let ty = "crate::__rydshift_extern_syn::punctuated::Punctuated<T, P>";
    for header in [
        format!("impl<T, P> crate::__rydshift_wire::Decode for {ty} where {ty}: {host}::Decode {{"),
        format!("impl<T, P> crate::__rydshift_wire::Forget for {ty} where {ty}: {host}::Forget {{"),
        format!(
            "impl<'held, T, P> crate::__rydshift_wire::lend::Lent<'held> for {ty} where {ty}: crate::__rydshift_wire::Decode {{"
        ),
    ] {
        assert!(written.contains(&header), "{header}\n{written}");
    }
    assert!(!written.contains("Encode for"), "{written}");
}

#[test]
fn a_type_holding_one_only_its_crate_can_build_requires_the_codec_of_that() {
    let polygon = "crate::__rydshift_extern_shapes::Polygon<T>";
    let geometry = Record {
        relay: Default::default(),
        name: "crate::__rydshift_extern_shapes::Geometry".to_owned(),
        parameters: vec![RecordParameter::Type {
            name: "T".to_owned(),
            sized: true,
            read: false,
        }],
        bounds: vec!["T: shapes::Number".to_owned()],
        through: vec![polygon.to_owned()],
        relays: BTreeSet::new(),
        run_lived: BTreeSet::new(),
        lasting: false,
        place: place(),
        codec: RecordCodec::Fields {
            shape: RecordShape::Struct(Fields::Tuple(1)),
            crossing: RecordCrossing::Bytes { ways: Ways::Both },
        },
        uses: BTreeSet::new(),
    };
    let written = codecs_module(&[&geometry]);
    let wire = "crate::__rydshift_wire";
    let name = "crate::__rydshift_extern_shapes::Geometry<T>";
    for header in [
        format!(
            "impl<T> {wire}::Encode for {name} where T: shapes::Number, {polygon}: {wire}::Encode {{"
        ),
        format!(
            "impl<T> {wire}::Give for {name} where T: shapes::Number, {polygon}: {wire}::Give {{"
        ),
        format!(
            "impl<T> {wire}::Decode for {name} where T: shapes::Number, {polygon}: {wire}::Decode {{"
        ),
    ] {
        assert!(written.contains(&header), "{header}\n{written}");
    }
}

#[test]
fn a_type_another_crates_type_holds_crosses_there_through_its_own_codec() {
    let mut row = record("Row", RecordShape::Struct(Fields::Tuple(1)));
    row.relays.insert("maps".to_owned());
    let written = codecs_module(&[&row]);
    let host = "crate::__rydshift_extern_maps::__rydshift_wire";
    for half in [
        format!("impl {host}::Encode for super::Row {{"),
        format!("impl {host}::Give for super::Row {{"),
        format!("impl {host}::Decode for super::Row {{"),
        format!("impl {host}::Forget for super::Row {{"),
        "crate::__rydshift_wire::Encode::encode(self, output).map_err(".to_owned(),
    ] {
        assert!(written.contains(&half), "{half}\n{written}");
    }
}

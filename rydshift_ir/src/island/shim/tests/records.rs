//! The codec of a struct or an enum: its fields in order, after the number of its variant,
//! and for a linked type generic over what the type is.

use std::collections::BTreeSet;

use super::super::{codecs_module, record_injections};
use super::{place, record};
use crate::island::classification::homes::Place;
use crate::island::classification::records::{
    Fields, Keyed, Record, RecordCodec, RecordCrossing, RecordParameter, RecordShape, Ways,
};
use crate::island::manifest::Position;

/// `record`, crossing as `crossing`.
fn crossing_as(mut record: Record, crossing: RecordCrossing) -> Record {
    if let RecordCodec::Fields {
        crossing: known, ..
    } = &mut record.codec
    {
        *known = crossing;
    }
    record
}

#[test]
fn a_struct_is_its_fields_in_order_whatever_they_are_named() {
    let named = record(
        "Row",
        RecordShape::Struct(Fields::Named(vec![
            "output".to_owned(),
            "r#type".to_owned(),
        ])),
    );
    assert_eq!(
        codecs_module(&[&named]),
        "mod __rydshift_codecs { impl crate::__rydshift_wire::Encode for super::Row { fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Give for super::Row { fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }, output)?; crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field1) }, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Row { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, crate::__rydshift_wire::Malformed> { crate::__rydshift_extern_core::result::Result::Ok(Self { output: crate::__rydshift_wire::Decode::decode(input)?, r#type: crate::__rydshift_wire::Decode::decode(input)? }) } } impl crate::__rydshift_wire::Forget for super::Row { fn forget(self) { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }); crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field1) }); } } } } impl<'held> crate::__rydshift_wire::lend::Lent<'held> for super::Row { type Held = crate::__rydshift_wire::taken::Taken<Self>; fn lend(held: &'held Self::Held) -> crate::__rydshift_extern_core::result::Result<Self, crate::__rydshift_wire::Malformed> { held.take() } } }"
    );
}

#[test]
fn a_struct_crossing_one_way_has_only_that_half_of_its_codec() {
    let given = crossing_as(
        record("Given", RecordShape::Struct(Fields::Tuple(1))),
        RecordCrossing::Bytes { ways: Ways::Given },
    );
    let written = codecs_module(&[&given]);
    assert!(written.contains("crate::__rydshift_wire::Encode for super::Given {"));
    assert!(!written.contains("Decode for super::Given"));
    let lent = crossing_as(
        record("Lent", RecordShape::Struct(Fields::Tuple(1))),
        RecordCrossing::Bytes { ways: Ways::Lent },
    );
    let written = codecs_module(&[&lent]);
    assert!(written.contains("crate::__rydshift_wire::Decode for super::Lent {"));
    assert!(!written.contains("Encode for super::Lent"));
}

#[test]
fn a_struct_of_positions_and_one_of_nothing() {
    let pair = record("Pair", RecordShape::Struct(Fields::Tuple(2)));
    let written = codecs_module(&[&pair]);
    assert!(
        written.contains("match self { Self(field0, field1) => { ") && written.contains(
            "crate::__rydshift_extern_core::result::Result::Ok(Self(crate::__rydshift_wire::Decode::decode(input)?, crate::__rydshift_wire::Decode::decode(input)?))"
        ),
        "{written}"
    );
    let marker = record("Marker", RecordShape::Struct(Fields::Unit));
    let written = codecs_module(&[&marker]);
    assert!(
        written.contains(
            "match self { Self => { crate::__rydshift_extern_core::result::Result::Ok(()) } }"
        ) && written.contains("{ crate::__rydshift_extern_core::result::Result::Ok(Self) }"),
        "{written}"
    );
}

#[test]
fn a_linked_type_has_a_codec_generic_over_it_requiring_what_it_requires() {
    let reading = Record {
        name: "crate::__rydshift_extern_dependency::Reading".to_owned(),
        parameters: vec![
            RecordParameter::Type {
                name: "T".to_owned(),
                sized: true,
                keyed: Keyed::default(),
                read: true,
            },
            RecordParameter::Type {
                name: "U".to_owned(),
                sized: false,
                keyed: Keyed::default(),
                read: true,
            },
            RecordParameter::Const {
                name: "N".to_owned(),
                ty: "usize".to_owned(),
            },
        ],
        bounds: vec!["T: core::marker::Copy".to_owned()],
        through: Vec::new(),
        relays: BTreeSet::new(),
        place: place(),
        codec: RecordCodec::Fields {
            shape: RecordShape::Struct(Fields::Tuple(1)),
            crossing: RecordCrossing::Bytes { ways: Ways::Both },
        },
        uses: BTreeSet::new(),
    };
    let written = codecs_module(&[&reading]);
    assert!(
        written.contains(
            "impl<T: crate::__rydshift_wire::Encode, U: crate::__rydshift_wire::Encode + ?crate::__rydshift_extern_core::marker::Sized, const N: usize> crate::__rydshift_wire::Encode for crate::__rydshift_extern_dependency::Reading<T, U, N> where T: core::marker::Copy {"
        ) && written.contains(
            "impl<T: crate::__rydshift_wire::Decode, U: crate::__rydshift_wire::Decode + ?crate::__rydshift_extern_core::marker::Sized, const N: usize> crate::__rydshift_wire::Decode for crate::__rydshift_extern_dependency::Reading<T, U, N> where T: core::marker::Copy {"
        ),
        "{written}"
    );
}

#[test]
fn a_parameter_in_an_ordered_key_is_written_where_given_and_compared_where_read() {
    let map = Record {
        name: "crate::__rydshift_extern_dependency::Map".to_owned(),
        parameters: vec![
            RecordParameter::Type {
                name: "K".to_owned(),
                sized: true,
                keyed: Keyed {
                    ordered: true,
                    hashed: false,
                },
                read: true,
            },
            RecordParameter::Type {
                name: "V".to_owned(),
                sized: true,
                keyed: Keyed::default(),
                read: true,
            },
        ],
        bounds: Vec::new(),
        through: Vec::new(),
        relays: BTreeSet::new(),
        place: place(),
        codec: RecordCodec::Fields {
            shape: RecordShape::Struct(Fields::Tuple(1)),
            crossing: RecordCrossing::Bytes { ways: Ways::Both },
        },
        uses: BTreeSet::new(),
    };
    let written = codecs_module(&[&map]);
    let wire = "crate::__rydshift_wire";
    for header in [
        format!("impl<K: {wire}::Encode, V: {wire}::Encode> {wire}::Encode for"),
        format!("impl<K: {wire}::Give + {wire}::Encode, V: {wire}::Give> {wire}::Give for"),
        format!(
            "impl<K: {wire}::Decode + crate::__rydshift_extern_core::cmp::Ord, V: {wire}::Decode> {wire}::Decode for"
        ),
        format!("impl<K: {wire}::Forget, V: {wire}::Forget> {wire}::Forget for"),
    ] {
        assert!(written.contains(&header), "{header}\n{written}");
    }
}

#[test]
fn a_parameter_in_a_hashed_key_is_hashed_where_read_and_bounded_once_where_given() {
    let keyed = |ordered| Keyed {
        ordered,
        hashed: true,
    };
    let index = Record {
        name: "crate::__rydshift_extern_dependency::Index".to_owned(),
        parameters: vec![
            RecordParameter::Type {
                name: "K".to_owned(),
                sized: true,
                keyed: keyed(false),
                read: true,
            },
            RecordParameter::Type {
                name: "B".to_owned(),
                sized: true,
                keyed: keyed(true),
                read: true,
            },
        ],
        bounds: Vec::new(),
        through: Vec::new(),
        relays: BTreeSet::new(),
        place: place(),
        codec: RecordCodec::Fields {
            shape: RecordShape::Struct(Fields::Tuple(2)),
            crossing: RecordCrossing::Bytes { ways: Ways::Both },
        },
        uses: BTreeSet::new(),
    };
    let written = codecs_module(&[&index]);
    let wire = "crate::__rydshift_wire";
    for header in [
        format!("impl<K: {wire}::Encode, B: {wire}::Encode> {wire}::Encode for"),
        format!(
            "impl<K: {wire}::Give + {wire}::Encode, B: {wire}::Give + {wire}::Encode> {wire}::Give for"
        ),
        format!(
            "impl<K: {wire}::Decode + crate::__rydshift_extern_core::cmp::Eq + crate::__rydshift_extern_core::hash::Hash, B: {wire}::Decode + crate::__rydshift_extern_core::cmp::Ord + crate::__rydshift_extern_core::cmp::Eq + crate::__rydshift_extern_core::hash::Hash> {wire}::Decode for"
        ),
    ] {
        assert!(written.contains(&header), "{header}\n{written}");
    }
}

#[test]
fn an_enum_is_the_number_of_its_variant_and_then_the_variant() {
    let shape = record(
        "Shape",
        RecordShape::Enum(vec![
            ("Empty".to_owned(), Fields::Unit),
            ("Circle".to_owned(), Fields::Tuple(1)),
            (
                "Rectangle".to_owned(),
                Fields::Named(vec!["width".to_owned(), "height".to_owned()]),
            ),
        ]),
    );
    assert_eq!(
        codecs_module(&[&shape]),
        "mod __rydshift_codecs { impl crate::__rydshift_wire::Encode for super::Shape { fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self::Empty => { crate::__rydshift_wire::encode_variant(0, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } Self::Circle(field0) => { crate::__rydshift_wire::encode_variant(1, output)?; crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } Self::Rectangle { width: field0, height: field1 } => { crate::__rydshift_wire::encode_variant(2, output)?; crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Give for super::Shape { fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self::Empty => { crate::__rydshift_wire::encode_variant(0, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } Self::Circle(field0) => { crate::__rydshift_wire::encode_variant(1, output)?; crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } Self::Rectangle { width: field0, height: field1 } => { crate::__rydshift_wire::encode_variant(2, output)?; crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }, output)?; crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field1) }, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Shape { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, crate::__rydshift_wire::Malformed> { match crate::__rydshift_wire::decode_variant(input)? { 0 => crate::__rydshift_extern_core::result::Result::Ok(Self::Empty), 1 => crate::__rydshift_extern_core::result::Result::Ok(Self::Circle(crate::__rydshift_wire::Decode::decode(input)?)), 2 => crate::__rydshift_extern_core::result::Result::Ok(Self::Rectangle { width: crate::__rydshift_wire::Decode::decode(input)?, height: crate::__rydshift_wire::Decode::decode(input)? }), index => crate::__rydshift_extern_core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) } } } impl crate::__rydshift_wire::Forget for super::Shape { fn forget(self) { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self::Empty => {} Self::Circle(field0) => { crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }); } Self::Rectangle { width: field0, height: field1 } => { crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }); crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field1) }); } } } } impl<'held> crate::__rydshift_wire::lend::Lent<'held> for super::Shape { type Held = crate::__rydshift_wire::taken::Taken<Self>; fn lend(held: &'held Self::Held) -> crate::__rydshift_extern_core::result::Result<Self, crate::__rydshift_wire::Malformed> { held.take() } } }"
    );
}

#[test]
fn an_enum_of_no_variants_has_no_value_to_write_and_none_to_read() {
    let never = record("Never", RecordShape::Enum(Vec::new()));
    let written = codecs_module(&[&never]);
    assert!(
        written.contains("{ match *self {} }")
            && written.contains("{ index => crate::__rydshift_extern_core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) }"),
        "{written}"
    );
}

#[test]
fn a_struct_that_borrows_is_lent_from_what_is_held_for_each_field_at_every_lifetime() {
    let mut rules = record(
        "Rules",
        RecordShape::Struct(Fields::Named(vec!["names".to_owned(), "limit".to_owned()])),
    );
    rules = crossing_as(
        rules,
        RecordCrossing::Borrowing {
            lifetimes: 2,
            ways: Ways::Lent,
        },
    );
    let written = codecs_module(&[&rules]);
    let lend = "crate::__rydshift_wire::lend";
    for expected in [
        format!(
            "impl<'held> {lend}::Lent<'held> for super::Rules<'held, 'held> {{ type Held = {lend}::LentFields<super::Rules<'static, 'static>>;"
        ),
        "crate::__rydshift_extern_core::result::Result::Ok(Self { names: held.field(0)?, limit: held.field(1)? })"
            .to_owned(),
        format!("impl {lend}::LentRecord for super::Rules<'static, 'static> {{"),
        format!(
            "let held = held.read(input, |record: &Self| {{ let Self {{ limit: field, .. }} = record; {lend}::held_of(field) }})?;"
        ),
    ] {
        assert!(written.contains(&expected), "{expected} in {written}");
    }
    // No codec that writes one: a value that borrows is only ever lent.
    assert!(!written.contains("Encode for"), "{written}");
}

#[test]
fn an_enum_that_borrows_reads_the_fields_of_the_variant_it_is() {
    let mut shape = record(
        "Shape",
        RecordShape::Enum(vec![
            ("Empty".to_owned(), Fields::Unit),
            ("Named".to_owned(), Fields::Tuple(2)),
        ]),
    );
    shape = crossing_as(
        shape,
        RecordCrossing::Borrowing {
            lifetimes: 1,
            ways: Ways::Lent,
        },
    );
    let written = codecs_module(&[&shape]);
    let lend = "crate::__rydshift_wire::lend";
    for expected in [
        "match held.variant() { 0 => crate::__rydshift_extern_core::result::Result::Ok(Self::Empty), 1 => crate::__rydshift_extern_core::result::Result::Ok(Self::Named(held.field(0)?, held.field(1)?)), index => crate::__rydshift_extern_core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) }".to_owned(),
        format!(
            "1 => {{ let held = {lend}::LentFields::new(1); let held = held.read(input, |record: &Self| {{ if let Self::Named(field, ..) = record {{ {lend}::held_of(field) }} else {{ {lend}::Held::new() }} }})?; let held = held.read(input, |record: &Self| {{ if let Self::Named(_, field, ..) = record {{ {lend}::held_of(field) }} else {{ {lend}::Held::new() }} }})?; crate::__rydshift_extern_core::result::Result::Ok(held) }}"
        ),
    ] {
        assert!(written.contains(&expected), "{expected} in {written}");
    }
}

#[test]
fn a_struct_that_borrows_given_back_is_written_as_what_it_borrows_and_never_read() {
    let mut finding = record(
        "Finding",
        RecordShape::Struct(Fields::Named(vec!["name".to_owned()])),
    );
    finding = crossing_as(
        finding,
        RecordCrossing::Borrowing {
            lifetimes: 0,
            ways: Ways::Given,
        },
    );
    let written = codecs_module(&[&finding]);
    assert!(
        written.contains("impl crate::__rydshift_wire::Encode for super::Finding {"),
        "{written}"
    );
    // What it borrows holds no value the island keeps, so it is given as it is written.
    assert!(
        written.contains("impl crate::__rydshift_wire::Give for super::Finding { fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { crate::__rydshift_wire::Encode::encode(&self, output) } }"),
        "{written}"
    );
    assert!(!written.contains("Decode for"), "{written}");
    assert!(!written.contains("Lent<'held>"), "{written}");
    // Both ways, it is written and lent.
    finding = crossing_as(
        finding,
        RecordCrossing::Borrowing {
            lifetimes: 1,
            ways: Ways::Both,
        },
    );
    let both = codecs_module(&[&finding]);
    assert!(
        both.contains(
            "impl<'__rydshiftr0> crate::__rydshift_wire::Encode for super::Finding<'__rydshiftr0> {"
        ),
        "{both}"
    );
    // What is lent is let go of field by field after the call, with no `Drop` of its run.
    assert!(
        both.contains("impl crate::__rydshift_wire::Forget for super::Finding<'_> {"),
        "{both}"
    );
    assert!(
        both.contains("Lent<'held> for super::Finding<'held>"),
        "{both}"
    );
}

#[test]
fn an_enum_that_borrows_generic_over_a_type_given_back_names_its_lifetimes_as_declared() {
    let mut reference = record(
        "Reference",
        RecordShape::Enum(vec![
            ("Borrowed".to_owned(), Fields::Tuple(1)),
            ("Copied".to_owned(), Fields::Tuple(1)),
        ]),
    );
    reference.parameters = vec![
        RecordParameter::Lifetime {
            name: "'b".to_owned(),
        },
        RecordParameter::Lifetime {
            name: "'c".to_owned(),
        },
        RecordParameter::Type {
            name: "T".to_owned(),
            sized: false,
            keyed: Keyed::default(),
            read: true,
        },
    ];
    reference = crossing_as(
        reference,
        RecordCrossing::Borrowing {
            lifetimes: 2,
            ways: Ways::Given,
        },
    );
    let written = codecs_module(&[&reference]);
    assert!(
        written.contains("impl<'b, 'c, T: crate::__rydshift_wire::Encode + ?crate::__rydshift_extern_core::marker::Sized> crate::__rydshift_wire::Encode for super::Reference<'b, 'c, T> {"),
        "{written}"
    );
    assert!(
        written.contains("impl<'b, 'c, T: crate::__rydshift_wire::Encode + ?crate::__rydshift_extern_core::marker::Sized> crate::__rydshift_wire::Give for super::Reference<'b, 'c, T> { fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { crate::__rydshift_wire::Encode::encode(&self, output) } }"),
        "{written}"
    );
    assert!(!written.contains("__rydshiftr"), "{written}");
}

#[test]
fn a_linked_type_only_its_crate_can_build_crosses_through_that_crates_codec() {
    let error = Record {
        name: "crate::__rydshift_extern_parser::Error".to_owned(),
        parameters: Vec::new(),
        bounds: Vec::new(),
        through: Vec::new(),
        relays: BTreeSet::new(),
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
            "mod __rydshift_codecs {{ impl {wire}::Encode for crate::__rydshift_extern_parser::Error {{ fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {host}::Encode::encode(self, output).map_err(|too_long| {wire}::TooLong(too_long.0)) }} }} impl {wire}::Give for crate::__rydshift_extern_parser::Error {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {host}::Give::give(self, output).map_err(|too_long| {wire}::TooLong(too_long.0)) }} }} impl {wire}::Decode for crate::__rydshift_extern_parser::Error {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ let mut bridged = {host}::Input::new(input.rest()); let value = <Self as {host}::Decode>::decode(&mut bridged).map_err(|malformed| {{ let (kind, detail) = malformed.parts(); {wire}::Malformed::from_parts(kind, detail) }})?; *input = {wire}::Input::new(bridged.rest()); crate::__rydshift_extern_core::result::Result::Ok(value) }} }} impl {wire}::Forget for crate::__rydshift_extern_parser::Error {{ fn forget(self) {{ {host}::Forget::forget(self) }} }} impl<'held> {wire}::lend::Lent<'held> for crate::__rydshift_extern_parser::Error {{ type Held = {wire}::taken::Taken<Self>; fn lend(held: &'held Self::Held) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ held.take() }} }} }}"
        )
    );
}

#[test]
fn the_codecs_of_one_module_are_written_together_before_its_end() {
    let row = record("Row", RecordShape::Struct(Fields::Unit));
    let column = record("Column", RecordShape::Struct(Fields::Unit));
    let mut elsewhere = record("Cell", RecordShape::Struct(Fields::Unit));
    elsewhere.place = Place {
        file: "cells.rs".into(),
        position: Position::Brace(12),
    };
    let injections = record_injections([&row, &elsewhere, &column]);
    assert_eq!(injections.len(), 2);
    let together = injections
        .iter()
        .find(|injection| injection.file == place().file)
        .map(|injection| injection.source.as_str())
        .unwrap_or_default();
    assert!(
        together.contains("for super::Row {") && together.contains("for super::Column {"),
        "{together}"
    );
    assert!(!together.contains('\n'), "{together}");
}

#[test]
fn a_value_the_island_keeps_inside_one_lent_is_read_as_a_copy_where_it_is_kept() {
    let kept = Record {
        name: "super::Words".to_owned(),
        parameters: Vec::new(),
        bounds: Vec::new(),
        through: Vec::new(),
        relays: BTreeSet::new(),
        place: place(),
        codec: RecordCodec::Kept { lifetimes: 1 },
        uses: BTreeSet::new(),
    };
    let wire = "crate::__rydshift_wire";
    assert_eq!(
        codecs_module(&[&kept]),
        format!(
            "mod __rydshift_codecs {{ impl {wire}::Decode for super::Words<'_> {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ let address = <{wire}::handle::Address as {wire}::Decode>::decode(input)?; crate::__rydshift_extern_core::result::Result::Ok(unsafe {{ {wire}::handle::copied(address) }}) }} }} impl {wire}::Forget for super::Words<'_> {{ fn forget(self) {{ crate::__rydshift_extern_core::mem::forget(self) }} }}  }}"
        )
    );
}

#[test]
fn a_linked_type_only_its_crate_can_build_generic_over_types_requires_that_crates_codec_of_itself()
{
    let listed = Record {
        name: "crate::__rydshift_extern_syn::punctuated::Punctuated".to_owned(),
        parameters: vec![
            RecordParameter::Type {
                name: "T".to_owned(),
                sized: true,
                keyed: Keyed::default(),
                read: false,
            },
            RecordParameter::Type {
                name: "P".to_owned(),
                sized: true,
                keyed: Keyed::default(),
                read: false,
            },
        ],
        bounds: Vec::new(),
        through: vec!["crate::__rydshift_extern_syn::punctuated::Punctuated<T, P>".to_owned()],
        relays: BTreeSet::new(),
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
            "impl<'held, T, P> crate::__rydshift_wire::lend::Lent<'held> for {ty} where {ty}: {host}::Decode + {host}::Forget {{"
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
        name: "crate::__rydshift_extern_shapes::Geometry".to_owned(),
        parameters: vec![RecordParameter::Type {
            name: "T".to_owned(),
            sized: true,
            keyed: Keyed::default(),
            read: false,
        }],
        bounds: vec!["T: shapes::Number".to_owned()],
        through: vec![polygon.to_owned()],
        relays: BTreeSet::new(),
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
            "impl<T> {wire}::Give for {name} where T: shapes::Number, {polygon}: {wire}::Give + {wire}::Encode {{"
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

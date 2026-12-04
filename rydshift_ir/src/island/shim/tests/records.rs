//! The codec of a struct or an enum: its fields in order, after the number of its variant,
//! and for a linked type generic over what the type is.

use super::super::exports_module;
use super::{place, record};
use crate::island::classification::records::{
    Fields, Record, RecordCrossing, RecordParameter, RecordShape, Ways,
};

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
        exports_module(&[], &[&named], &[]),
        "mod __rydshift_exports { use super::*; impl crate::__rydshift_wire::Encode for super::Row { fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; ::core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Row { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> ::core::result::Result<Self, crate::__rydshift_wire::Malformed> { ::core::result::Result::Ok(Self { output: crate::__rydshift_wire::Decode::decode(input)?, r#type: crate::__rydshift_wire::Decode::decode(input)? }) } } }"
    );
}

#[test]
fn a_struct_crossing_one_way_has_only_that_half_of_its_codec() {
    let given = Record {
        crossing: RecordCrossing::Bytes { ways: Ways::Given },
        ..record("Given", RecordShape::Struct(Fields::Tuple(1)))
    };
    let written = exports_module(&[], &[&given], &[]);
    assert!(written.contains("crate::__rydshift_wire::Encode for super::Given {"));
    assert!(!written.contains("Decode for super::Given"));
    let lent = Record {
        crossing: RecordCrossing::Bytes { ways: Ways::Lent },
        ..record("Lent", RecordShape::Struct(Fields::Tuple(1)))
    };
    let written = exports_module(&[], &[&lent], &[]);
    assert!(written.contains("crate::__rydshift_wire::Decode for super::Lent {"));
    assert!(!written.contains("Encode for super::Lent"));
}

#[test]
fn a_struct_of_positions_and_one_of_nothing() {
    let pair = record("Pair", RecordShape::Struct(Fields::Tuple(2)));
    let written = exports_module(&[], &[&pair], &[]);
    assert!(
        written.contains("match self { Self(field0, field1) => { ") && written.contains(
            "::core::result::Result::Ok(Self(crate::__rydshift_wire::Decode::decode(input)?, crate::__rydshift_wire::Decode::decode(input)?))"
        ),
        "{written}"
    );
    let marker = record("Marker", RecordShape::Struct(Fields::Unit));
    let written = exports_module(&[], &[&marker], &[]);
    assert!(
        written.contains("match self { Self => { ::core::result::Result::Ok(()) } }")
            && written.contains("{ ::core::result::Result::Ok(Self) }"),
        "{written}"
    );
}

#[test]
fn a_linked_type_has_a_codec_generic_over_it_requiring_what_it_requires() {
    let reading = Record {
        name: "::dependency::Reading".to_owned(),
        parameters: vec![
            RecordParameter::Type {
                name: "T".to_owned(),
                sized: true,
            },
            RecordParameter::Type {
                name: "U".to_owned(),
                sized: false,
            },
            RecordParameter::Const {
                name: "N".to_owned(),
                ty: "usize".to_owned(),
            },
        ],
        bounds: vec!["T: core::marker::Copy".to_owned()],
        place: place(),
        shape: RecordShape::Struct(Fields::Tuple(1)),
        crossing: RecordCrossing::Bytes { ways: Ways::Both },
    };
    let written = exports_module(&[], &[&reading], &[]);
    assert!(
        written.contains(
            "impl<T: crate::__rydshift_wire::Encode, U: crate::__rydshift_wire::Encode + ?::core::marker::Sized, const N: usize> crate::__rydshift_wire::Encode for ::dependency::Reading<T, U, N> where T: core::marker::Copy {"
        ) && written.contains(
            "impl<T: crate::__rydshift_wire::Decode, U: crate::__rydshift_wire::Decode + ?::core::marker::Sized, const N: usize> crate::__rydshift_wire::Decode for ::dependency::Reading<T, U, N> where T: core::marker::Copy {"
        ),
        "{written}"
    );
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
        exports_module(&[], &[&shape], &[]),
        "mod __rydshift_exports { use super::*; impl crate::__rydshift_wire::Encode for super::Shape { fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self::Empty => { crate::__rydshift_wire::encode_variant(0, output)?; ::core::result::Result::Ok(()) } Self::Circle(field0) => { crate::__rydshift_wire::encode_variant(1, output)?; crate::__rydshift_wire::Encode::encode(field0, output)?; ::core::result::Result::Ok(()) } Self::Rectangle { width: field0, height: field1 } => { crate::__rydshift_wire::encode_variant(2, output)?; crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; ::core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Shape { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> ::core::result::Result<Self, crate::__rydshift_wire::Malformed> { match crate::__rydshift_wire::decode_variant(input)? { 0 => ::core::result::Result::Ok(Self::Empty), 1 => ::core::result::Result::Ok(Self::Circle(crate::__rydshift_wire::Decode::decode(input)?)), 2 => ::core::result::Result::Ok(Self::Rectangle { width: crate::__rydshift_wire::Decode::decode(input)?, height: crate::__rydshift_wire::Decode::decode(input)? }), index => ::core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) } } } }"
    );
}

#[test]
fn an_enum_of_no_variants_has_no_value_to_write_and_none_to_read() {
    let never = record("Never", RecordShape::Enum(Vec::new()));
    let written = exports_module(&[], &[&never], &[]);
    assert!(
        written.contains("{ match *self {} }")
            && written.contains("{ index => ::core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) }"),
        "{written}"
    );
}

#[test]
fn a_struct_that_borrows_is_lent_from_what_is_held_for_each_field_at_every_lifetime() {
    let mut rules = record(
        "Rules",
        RecordShape::Struct(Fields::Named(vec!["names".to_owned(), "limit".to_owned()])),
    );
    rules.crossing = RecordCrossing::Borrowing {
        lifetimes: 2,
        ways: Ways::Lent,
    };
    let written = exports_module(&[], &[&rules], &[]);
    let lend = "crate::__rydshift_wire::lend";
    for expected in [
        format!(
            "impl<'held> {lend}::Lent<'held> for super::Rules<'held, 'held> {{ type Held = {lend}::LentFields<super::Rules<'static, 'static>>;"
        ),
        "::core::result::Result::Ok(Self { names: held.field(0)?, limit: held.field(1)? })"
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
    shape.crossing = RecordCrossing::Borrowing {
        lifetimes: 1,
        ways: Ways::Lent,
    };
    let written = exports_module(&[], &[&shape], &[]);
    let lend = "crate::__rydshift_wire::lend";
    for expected in [
        "match held.variant() { 0 => ::core::result::Result::Ok(Self::Empty), 1 => ::core::result::Result::Ok(Self::Named(held.field(0)?, held.field(1)?)), index => ::core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) }".to_owned(),
        format!(
            "1 => {{ let held = {lend}::LentFields::new(1); let held = held.read(input, |record: &Self| {{ if let Self::Named(field, ..) = record {{ {lend}::held_of(field) }} else {{ {lend}::Held::new() }} }})?; let held = held.read(input, |record: &Self| {{ if let Self::Named(_, field, ..) = record {{ {lend}::held_of(field) }} else {{ {lend}::Held::new() }} }})?; ::core::result::Result::Ok(held) }}"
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
    finding.crossing = RecordCrossing::Borrowing {
        lifetimes: 0,
        ways: Ways::Given,
    };
    let written = exports_module(&[], &[&finding], &[]);
    assert!(
        written.contains("impl crate::__rydshift_wire::Encode for super::Finding {"),
        "{written}"
    );
    assert!(!written.contains("Decode for"), "{written}");
    assert!(!written.contains("Lent<'held>"), "{written}");
    // Both ways, it is written and lent.
    finding.crossing = RecordCrossing::Borrowing {
        lifetimes: 1,
        ways: Ways::Both,
    };
    let both = exports_module(&[], &[&finding], &[]);
    assert!(both.contains("Encode for super::Finding {"), "{both}");
    assert!(
        both.contains("Lent<'held> for super::Finding<'held>"),
        "{both}"
    );
}

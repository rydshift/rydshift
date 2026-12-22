//! A struct or an enum generic over a type no field reads, which its codec bounds by nothing:
//! lent where it borrows, and written and read where it does not.

use super::super::codecs_module;
use super::record;
use crate::adt::Pointer;
use crate::island::classification::handles::Instances;
use crate::island::classification::records::{
    Celled, Fields, KeptValue, Record, RecordCodec, RecordCrossing, RecordParameter, RecordShape,
    Ways,
};

#[test]
fn a_record_generic_over_what_only_a_marker_names_is_lent_at_any_of_it() {
    let mut failure = record(
        "Failure",
        RecordShape::Struct(Fields::Named(vec!["inner".to_owned(), "style".to_owned()])),
    );
    failure.parameters = vec![RecordParameter::Type {
        name: "S".to_owned(),
        sized: true,
        read: false,
    }];
    failure.bounds = vec!["S: crate::Style".to_owned()];
    if let RecordCodec::Fields { crossing, .. } = &mut failure.codec {
        *crossing = RecordCrossing::Borrowing {
            lifetimes: 0,
            ways: Ways::Lent,
            cells: Celled::Never,
        };
    }
    let written = codecs_module(&[&failure]);
    let lend = "crate::__rydshift_wire::lend";
    for expected in [
        format!(
            "impl<'held, S> {lend}::Lent<'held> for super::Failure<S> where S: crate::Style {{ fn lend(input: &mut crate::__rydshift_wire::Input<'_>, held: &'held {lend}::Held)"
        ),
        "impl<'held, S> crate::__rydshift_wire::Forget for super::Failure<S> where S: crate::Style {"
            .to_owned(),
    ] {
        assert!(written.contains(&expected), "{expected} in {written}");
    }
}

/// A struct that borrows text at `'text`, beside text it may borrow for the rest of the run.
fn rules() -> Record {
    let mut rules = record(
        "Rules",
        RecordShape::Struct(Fields::Named(vec!["name".to_owned(), "kind".to_owned()])),
    );
    if let RecordCodec::Fields { crossing, .. } = &mut rules.codec {
        *crossing = RecordCrossing::Borrowing {
            lifetimes: 1,
            ways: Ways::Lent,
            cells: Celled::Never,
        };
    }
    rules
}

#[test]
fn a_field_that_borrows_text_for_the_run_is_read_as_the_island_keeps_it() {
    let mut rules = rules();
    rules.run_lived.insert((0, 1));
    let written = codecs_module(&[&rules]);
    let expected = "name: crate::__rydshift_wire::lend::Lent::lend(input, held)?, kind: crate::__rydshift_wire::Decode::decode(input)? }";
    assert!(written.contains(expected), "{expected} in {written}");
}

#[test]
fn a_record_that_borrows_anything_else_for_the_run_is_lent_for_it_alone() {
    let mut rules = rules();
    rules.lasting = true;
    let written = codecs_module(&[&rules]);
    let expected = "impl crate::__rydshift_wire::lend::Lent<'static> for super::Rules<'static> { fn lend(input: &mut crate::__rydshift_wire::Input<'_>, held: &'static crate::__rydshift_wire::lend::Held)";
    assert!(written.contains(expected), "{expected} in {written}");
}

#[test]
fn a_record_generic_over_what_only_a_marker_names_is_written_at_any_of_it() {
    let mut failure = record(
        "Failure",
        RecordShape::Struct(Fields::Named(vec!["inner".to_owned(), "style".to_owned()])),
    );
    failure.parameters = vec![
        RecordParameter::Type {
            name: "S".to_owned(),
            sized: true,
            read: false,
        },
        RecordParameter::Type {
            name: "U".to_owned(),
            sized: false,
            read: false,
        },
    ];
    let written = codecs_module(&[&failure]);
    for expected in [
        "impl<S, U: ?crate::__rydshift_extern_core::marker::Sized> crate::__rydshift_wire::Encode for super::Failure<S, U> {",
        "impl<S, U: ?crate::__rydshift_extern_core::marker::Sized> crate::__rydshift_wire::Decode for super::Failure<S, U> {",
    ] {
        assert!(written.contains(expected), "{expected} in {written}");
    }
}

#[test]
fn a_value_kept_of_a_type_generic_over_what_only_a_marker_names_crosses_at_any_of_it() {
    let mut failure = record("Failure", RecordShape::Struct(Fields::Unit));
    failure.parameters = vec![RecordParameter::Type {
        name: "S".to_owned(),
        sized: true,
        read: false,
    }];
    failure.bounds = vec!["S: crate::Style".to_owned()];
    failure.codec = RecordCodec::Kept {
        lifetimes: 0,
        value: KeptValue::Changing,
        pointer: Pointer::Thin,
        instances: Instances::Alike,
    };
    let written = codecs_module(&[&failure]);
    for expected in [
        "impl<S> crate::__rydshift_wire::Decode for super::Failure<S> where S: crate::Style {",
        "impl<S> crate::__rydshift_wire::Give for super::Failure<S> where S: crate::Style {",
        "impl<S> crate::__rydshift_wire::Forget for super::Failure<S> where S: crate::Style {",
    ] {
        assert!(written.contains(expected), "{expected} in {written}");
    }
}

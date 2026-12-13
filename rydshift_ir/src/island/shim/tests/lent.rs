//! A struct or an enum generic over a type no field reads, which its codec bounds by nothing:
//! lent where it borrows, and written and read where it does not.

use super::super::codecs_module;
use super::record;
use crate::island::classification::records::{
    Fields, Keyed, RecordCodec, RecordCrossing, RecordParameter, RecordShape, Ways,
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
        keyed: Keyed::default(),
        read: false,
    }];
    failure.bounds = vec!["S: crate::Style".to_owned()];
    if let RecordCodec::Fields { crossing, .. } = &mut failure.codec {
        *crossing = RecordCrossing::Borrowing {
            lifetimes: 0,
            ways: Ways::Lent,
        };
    }
    let written = codecs_module(&[&failure]);
    let lend = "crate::__rydshift_wire::lend";
    for expected in [
        format!(
            "impl<'held, S: 'static> {lend}::Lent<'held> for super::Failure<S> where S: crate::Style {{ type Held = {lend}::LentFields<super::Failure<S>>;"
        ),
        format!("impl<S: 'static> {lend}::LentRecord for super::Failure<S> where S: crate::Style {{"),
        "impl<S: 'static> crate::__rydshift_wire::Forget for super::Failure<S> where S: crate::Style {"
            .to_owned(),
    ] {
        assert!(written.contains(&expected), "{expected} in {written}");
    }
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
            keyed: Keyed::default(),
            read: false,
        },
        RecordParameter::Type {
            name: "U".to_owned(),
            sized: false,
            keyed: Keyed::default(),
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
        keyed: Keyed::default(),
        read: false,
    }];
    failure.bounds = vec!["S: crate::Style".to_owned()];
    failure.codec = RecordCodec::Kept {
        lifetimes: 0,
        copied: false,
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

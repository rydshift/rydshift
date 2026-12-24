//! The codec of a struct or an enum: its fields in order, after the number of its variant,
//! and for a linked type generic over what the type is.

use std::collections::BTreeSet;

use super::super::{codecs_module, record_injections};
use super::{place, record};
use crate::adt::Pointer;
use crate::island::classification::handles::Instances;
use crate::island::classification::homes::Place;
use crate::island::classification::records::{
    Celled, Fields, KeptValue, Record, RecordCodec, RecordCrossing, RecordParameter, RecordShape,
    Ways,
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
        "mod __rydshift_codecs { impl crate::__rydshift_wire::Encode for super::Row { fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Give for super::Row { fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }, output)?; crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field1) }, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Row { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, crate::__rydshift_wire::Malformed> { crate::__rydshift_extern_core::result::Result::Ok(Self { output: crate::__rydshift_wire::Decode::decode(input)?, r#type: crate::__rydshift_wire::Decode::decode(input)? }) } } impl crate::__rydshift_wire::Forget for super::Row { fn forget(self) { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }); crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field1) }); } } } fn walk(&self, walker: &mut crate::__rydshift_wire::cells::Walker) { let _ = &walker; match self { Self { output: field0, r#type: field1 } => { walker.visit(field0); walker.visit(field1); } } } } impl<'held> crate::__rydshift_wire::lend::Lent<'held> for super::Row { fn lend(input: &mut crate::__rydshift_wire::Input<'_>, held: &'held crate::__rydshift_wire::lend::Held) -> crate::__rydshift_extern_core::result::Result<Self, crate::__rydshift_wire::Malformed> { crate::__rydshift_extern_core::result::Result::Ok(Self { output: crate::__rydshift_wire::lend::Lent::lend(input, held)?, r#type: crate::__rydshift_wire::lend::Lent::lend(input, held)? }) } } }"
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
        relay: Default::default(),
        name: "crate::__rydshift_extern_dependency::Reading".to_owned(),
        parameters: vec![
            RecordParameter::Type {
                name: "T".to_owned(),
                sized: true,
                read: true,
            },
            RecordParameter::Type {
                name: "U".to_owned(),
                sized: false,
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
        run_lived: BTreeSet::new(),
        lasting: false,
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
        "mod __rydshift_codecs { impl crate::__rydshift_wire::Encode for super::Shape { fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self::Empty => { crate::__rydshift_wire::encode_variant(0, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } Self::Circle(field0) => { crate::__rydshift_wire::encode_variant(1, output)?; crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } Self::Rectangle { width: field0, height: field1 } => { crate::__rydshift_wire::encode_variant(2, output)?; crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Give for super::Shape { fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self::Empty => { crate::__rydshift_wire::encode_variant(0, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } Self::Circle(field0) => { crate::__rydshift_wire::encode_variant(1, output)?; crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } Self::Rectangle { width: field0, height: field1 } => { crate::__rydshift_wire::encode_variant(2, output)?; crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }, output)?; crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field1) }, output)?; crate::__rydshift_extern_core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Shape { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, crate::__rydshift_wire::Malformed> { match crate::__rydshift_wire::decode_variant(input)? { 0 => crate::__rydshift_extern_core::result::Result::Ok(Self::Empty), 1 => crate::__rydshift_extern_core::result::Result::Ok(Self::Circle(crate::__rydshift_wire::Decode::decode(input)?)), 2 => crate::__rydshift_extern_core::result::Result::Ok(Self::Rectangle { width: crate::__rydshift_wire::Decode::decode(input)?, height: crate::__rydshift_wire::Decode::decode(input)? }), index => crate::__rydshift_extern_core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) } } } impl crate::__rydshift_wire::Forget for super::Shape { fn forget(self) { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self::Empty => {} Self::Circle(field0) => { crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }); } Self::Rectangle { width: field0, height: field1 } => { crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }); crate::__rydshift_wire::Forget::forget(unsafe { crate::__rydshift_extern_core::ptr::read(field1) }); } } } fn walk(&self, walker: &mut crate::__rydshift_wire::cells::Walker) { let _ = &walker; match self { Self::Empty => {} Self::Circle(field0) => { walker.visit(field0); } Self::Rectangle { width: field0, height: field1 } => { walker.visit(field0); walker.visit(field1); } } } } impl<'held> crate::__rydshift_wire::lend::Lent<'held> for super::Shape { fn lend(input: &mut crate::__rydshift_wire::Input<'_>, held: &'held crate::__rydshift_wire::lend::Held) -> crate::__rydshift_extern_core::result::Result<Self, crate::__rydshift_wire::Malformed> { match crate::__rydshift_wire::decode_variant(input)? { 0 => crate::__rydshift_extern_core::result::Result::Ok(Self::Empty), 1 => crate::__rydshift_extern_core::result::Result::Ok(Self::Circle(crate::__rydshift_wire::lend::Lent::lend(input, held)?)), 2 => crate::__rydshift_extern_core::result::Result::Ok(Self::Rectangle { width: crate::__rydshift_wire::lend::Lent::lend(input, held)?, height: crate::__rydshift_wire::lend::Lent::lend(input, held)? }), index => crate::__rydshift_extern_core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) } } } }"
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
            cells: Celled::Never,
        },
    );
    let written = codecs_module(&[&rules]);
    let lend = "crate::__rydshift_wire::lend";
    for expected in [
        format!("impl<'held> {lend}::Lent<'held> for super::Rules<'held, 'held> {{"),
        format!(
            "crate::__rydshift_extern_core::result::Result::Ok(Self {{ names: {lend}::Lent::lend(input, held)?, limit: {lend}::Lent::lend(input, held)? }})"
        ),
        "impl<'held> crate::__rydshift_wire::Forget for super::Rules<'held, 'held> {".to_owned(),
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
            cells: Celled::Never,
        },
    );
    let written = codecs_module(&[&shape]);
    let lend = "crate::__rydshift_wire::lend";
    for expected in [
        format!(
            "1 => crate::__rydshift_extern_core::result::Result::Ok(Self::Named({lend}::Lent::lend(input, held)?, {lend}::Lent::lend(input, held)?)), "
        ),
        "0 => crate::__rydshift_extern_core::result::Result::Ok(Self::Empty), ".to_owned(),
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
            cells: Celled::Never,
        },
    );
    let written = codecs_module(&[&finding]);
    assert!(
        written.contains("impl crate::__rydshift_wire::Encode for super::Finding {"),
        "{written}"
    );
    // It is given field by field, with no `Drop` of its run.
    assert!(
        written.contains("impl crate::__rydshift_wire::Give for super::Finding { fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value { Self { name: field0 } => { crate::__rydshift_wire::Give::give(unsafe { crate::__rydshift_extern_core::ptr::read(field0) }, output)?;"),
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
            cells: Celled::Never,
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
        both.contains("impl<'held> crate::__rydshift_wire::Forget for super::Finding<'held> {"),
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
            read: true,
        },
    ];
    reference = crossing_as(
        reference,
        RecordCrossing::Borrowing {
            lifetimes: 2,
            ways: Ways::Given,
            cells: Celled::Never,
        },
    );
    let written = codecs_module(&[&reference]);
    assert!(
        written.contains("impl<'b, 'c, T: crate::__rydshift_wire::Encode + ?crate::__rydshift_extern_core::marker::Sized> crate::__rydshift_wire::Encode for super::Reference<'b, 'c, T> {"),
        "{written}"
    );
    assert!(
        written.contains("impl<'b, 'c, T: crate::__rydshift_wire::Encode + ?crate::__rydshift_extern_core::marker::Sized> crate::__rydshift_wire::Give for super::Reference<'b, 'c, T> { fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), crate::__rydshift_wire::TooLong> { let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); match &*value {"),
        "{written}"
    );
    assert!(!written.contains("__rydshiftr"), "{written}");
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
fn a_value_the_island_keeps_inside_another_crosses_by_its_handle() {
    let kept = |value: KeptValue, pointer: Pointer| Record {
        relay: Default::default(),
        name: "super::Words".to_owned(),
        parameters: Vec::new(),
        bounds: Vec::new(),
        through: Vec::new(),
        relays: BTreeSet::new(),
        run_lived: BTreeSet::new(),
        lasting: false,
        place: place(),
        codec: RecordCodec::Kept {
            lifetimes: 1,
            value,
            pointer,
            instances: Instances::Alike,
        },
        uses: BTreeSet::new(),
    };
    let wire = "crate::__rydshift_wire";
    let copy = format!("unsafe {{ {wire}::handle::copied(address) }}");
    let moved = codecs_module(&[&kept(KeptValue::Frozen, Pointer::Thin)]);
    for expected in [
        format!("impl {wire}::Encode for super::Words<'_> {{"),
        format!("{wire}::Encode::encode(&{wire}::handle::show(self), output)"),
        format!("impl {wire}::Give for super::Words<'_> {{"),
        format!("{wire}::Encode::encode(&{wire}::handle::give(self), output)"),
        format!(
            "Result::Ok(unsafe {{ {wire}::handle::read(address, input, {wire}::handle::Inside::Frozen) }})"
        ),
        format!(
            "impl {wire}::Forget for super::Words<'_> {{ fn forget(self) {{ crate::__rydshift_extern_core::mem::forget(self) }} fn walk(&self, walker: &mut {wire}::cells::Walker) {{ walker.named(self) }} }}"
        ),
        // Behind a reference it is lent where it is kept, and so is a slice of it.
        format!("Ok(unsafe {{ {wire}::handle::borrow_placed(placed) }})"),
        format!("Ok(unsafe {{ {wire}::handle::borrow_placed_mut(placed) }})"),
        format!("Ok(unsafe {{ {wire}::handle::borrow_elements(elements) }})"),
        format!(
            "Ok({wire}::lend::Changing::lent(unsafe {{ {wire}::handle::borrow_elements_mut(elements) }}))"
        ),
    ] {
        assert!(moved.contains(&expected), "{expected} in {moved}");
    }
    // One that may change is found where what holds it is.
    let changing = codecs_module(&[&kept(KeptValue::Changing, Pointer::Thin)]);
    for expected in [
        format!("handle::read(address, input, {wire}::handle::Inside::Changing)"),
        format!("fn walk(&self, walker: &mut {wire}::cells::Walker) {{ walker.kept(self) }}"),
    ] {
        assert!(changing.contains(&expected), "{expected} in {changing}");
    }
    // One of a `Copy` type stays the host's however it is read.
    let copied = codecs_module(&[&kept(KeptValue::Copy, Pointer::Thin)]);
    assert!(copied.contains(&format!("Result::Ok({copy})")), "{copied}");
    // One only a pointer knows the size of is in no value but behind a reference or a box.
    let wide = codecs_module(&[&kept(KeptValue::Frozen, Pointer::Wide)]);
    for expected in [
        format!("impl<'held> {wire}::lend::Lent<'held> for &'held super::Words<'held> {{"),
        format!("impl<'held> {wire}::lend::Lent<'held> for &'held mut super::Words<'held> {{"),
        format!(
            "impl<'held> {wire}::Give for crate::__rydshift_extern_std::boxed::Box<super::Words<'held>> {{"
        ),
        format!("{wire}::handle::Placed::of_words(address, extent)"),
        // An `Rc` or an `Arc` of one is the box it is kept in, and a dead one is made of its
        // pointer's metadata.
        format!("impl<'held> {wire}::held::Held for super::Words<'held> {{"),
        format!("{wire}::held::wide::dead_rc::<Self>(extent)"),
        format!(
            "impl<'held> {wire}::shared::weak::sync::Dangling for crate::__rydshift_extern_std::sync::Weak<super::Words<'held>> {{"
        ),
    ] {
        assert!(wide.contains(&expected), "{expected} in {wide}");
    }
}

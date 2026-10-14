//! The Rust written into a crate with islands, as text.

use std::path::PathBuf;

use super::{Exported, entries_module, entry_exports, exports_module, support_module, wire_module};
use crate::ir::island::Scalar;
use crate::ir::types::{FloatType, IntType};
use crate::island::classification::{
    Crossing, Fields, Home, Lend, Place, Record, RecordShape, Safety,
};
use crate::island::manifest::Position;

fn place() -> Place {
    Place {
        file: PathBuf::from("lib.rs"),
        position: Position::End,
    }
}

fn home(function: &str, safety: Safety) -> Home {
    Home {
        place: place(),
        function: function.to_owned(),
        safety,
    }
}

fn record(name: &str, shape: RecordShape) -> Record {
    Record {
        name: name.to_owned(),
        place: place(),
        shape,
    }
}

/// The function exported as `export`: `island_<n>` for `__rydshift_island_<n>`.
fn island_function(export: &str) -> String {
    format!("island_{}", export.rsplit('_').next().unwrap_or_default())
}

/// The one export written for a function with `crossing`.
fn export(name: &str, crossing: &Crossing, home: &Home) -> String {
    exports_module(
        &[Exported {
            export: name,
            function: island_function(name),
            crossing,
            home,
        }],
        &[],
    )
}

#[test]
fn an_export_runs_its_function_guarded_and_names_it_through_the_module_above() {
    let crossing = Crossing::Direct {
        params: vec![Scalar::Int(IntType::U8), Scalar::Float(FloatType::F64)],
        output: Some(Scalar::Bool),
    };
    assert_eq!(
        export(
            "__rydshift_island_7",
            &crossing,
            &home("super::mix", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_7\")] pub extern \"C\" fn island_7(argument0: u8, argument1: f64) -> bool { crate::__rydshift_support::guarded(|| super::mix(argument0, argument1)) } }"
    );
}

#[test]
fn a_function_that_returns_nothing_and_an_unsafe_one() {
    let nothing = Crossing::Direct {
        params: Vec::new(),
        output: None,
    };
    let letter = Crossing::Direct {
        params: vec![Scalar::Char],
        output: None,
    };
    let pulse = home("super::pulse", Safety::Safe);
    let poke = home("super::r#match", Safety::Unsafe);
    let functions = [
        Exported {
            export: "__rydshift_island_1",
            function: island_function("__rydshift_island_1"),
            crossing: &nothing,
            home: &pulse,
        },
        Exported {
            export: "__rydshift_island_2",
            function: island_function("__rydshift_island_2"),
            crossing: &letter,
            home: &poke,
        },
    ];
    assert_eq!(
        exports_module(&functions, &[]),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_1\")] pub extern \"C\" fn island_1() { crate::__rydshift_support::guarded(|| super::pulse()) } #[unsafe(export_name = \"__rydshift_island_2\")] pub extern \"C\" fn island_2(argument0: char) { crate::__rydshift_support::guarded(|| unsafe { super::r#match(argument0) }) } }"
    );
}

#[test]
fn an_export_in_bytes_holds_what_it_reads_and_hands_it_on_or_lends_it() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Owned, Lend::Lent],
    };
    assert_eq!(
        export(
            "__rydshift_island_4",
            &crossing,
            &home("<Counter as shapes::Shape>::label", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_4\")] pub extern \"C\" fn island_4() { crate::__rydshift_support::answered(|input, output| { let mut input = crate::__rydshift_wire::Input::new(input); let held0 = crate::__rydshift_wire::Decode::decode(&mut input)?; let held1 = crate::__rydshift_wire::Decode::decode(&mut input)?; input.finish()?; let answer = <Counter as shapes::Shape>::label(held0, crate::__rydshift_wire::Lent::lend(&held1)); crate::__rydshift_wire::Encode::encode(&answer, output)?; ::core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

#[test]
fn what_a_function_is_lent_to_change_is_written_back_however_the_call_ends() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Changed, Lend::Lent],
    };
    assert_eq!(
        export(
            "__rydshift_island_6",
            &crossing,
            &home("super::push", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_6\")] pub extern \"C\" fn island_6() { crate::__rydshift_support::answered(|input, output| { let mut input = crate::__rydshift_wire::Input::new(input); let mut held0 = crate::__rydshift_wire::Decode::decode(&mut input)?; let held1 = crate::__rydshift_wire::Decode::decode(&mut input)?; input.finish()?; let outcome = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| { let answer = super::push(crate::__rydshift_wire::LentMut::lend(&mut held0), crate::__rydshift_wire::Lent::lend(&held1)); let mut written = ::std::vec::Vec::new(); crate::__rydshift_wire::Encode::encode(&answer, &mut written).map(|()| written) })); crate::__rydshift_wire::Encode::encode(&held0, output)?; match outcome { ::core::result::Result::Ok(written) => output.extend(written?), ::core::result::Result::Err(panic) => ::std::panic::resume_unwind(panic) } ::core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

#[test]
fn an_unsafe_function_in_bytes_is_called_in_an_unsafe_block() {
    let crossing = Crossing::Bytes { params: Vec::new() };
    let written = export(
        "__rydshift_island_5",
        &crossing,
        &home("super::raw", Safety::Unsafe),
    );
    assert!(
        written.contains("input.finish()?; let answer = unsafe { super::raw() }; "),
        "{written}"
    );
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
        exports_module(&[], &[&named]),
        "mod __rydshift_exports { use super::*; impl crate::__rydshift_wire::Encode for super::Row { fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; ::core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Row { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> ::core::result::Result<Self, crate::__rydshift_wire::Malformed> { ::core::result::Result::Ok(Self { output: crate::__rydshift_wire::Decode::decode(input)?, r#type: crate::__rydshift_wire::Decode::decode(input)? }) } } }"
    );
}

#[test]
fn a_struct_of_positions_and_one_of_nothing() {
    let pair = record("Pair", RecordShape::Struct(Fields::Tuple(2)));
    let written = exports_module(&[], &[&pair]);
    assert!(
        written.contains("match self { Self(field0, field1) => { ") && written.contains(
            "::core::result::Result::Ok(Self(crate::__rydshift_wire::Decode::decode(input)?, crate::__rydshift_wire::Decode::decode(input)?))"
        ),
        "{written}"
    );
    let marker = record("Marker", RecordShape::Struct(Fields::Unit));
    let written = exports_module(&[], &[&marker]);
    assert!(
        written.contains("match self { Self => { ::core::result::Result::Ok(()) } }")
            && written.contains("{ ::core::result::Result::Ok(Self) }"),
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
        exports_module(&[], &[&shape]),
        "mod __rydshift_exports { use super::*; impl crate::__rydshift_wire::Encode for super::Shape { fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self::Empty => { crate::__rydshift_wire::encode_variant(0, output)?; ::core::result::Result::Ok(()) } Self::Circle(field0) => { crate::__rydshift_wire::encode_variant(1, output)?; crate::__rydshift_wire::Encode::encode(field0, output)?; ::core::result::Result::Ok(()) } Self::Rectangle { width: field0, height: field1 } => { crate::__rydshift_wire::encode_variant(2, output)?; crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; ::core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Shape { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> ::core::result::Result<Self, crate::__rydshift_wire::Malformed> { match crate::__rydshift_wire::decode_variant(input)? { 0 => ::core::result::Result::Ok(Self::Empty), 1 => ::core::result::Result::Ok(Self::Circle(crate::__rydshift_wire::Decode::decode(input)?)), 2 => ::core::result::Result::Ok(Self::Rectangle { width: crate::__rydshift_wire::Decode::decode(input)?, height: crate::__rydshift_wire::Decode::decode(input)? }), index => ::core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) } } } }"
    );
}

#[test]
fn an_enum_of_no_variants_has_no_value_to_write_and_none_to_read() {
    let never = record("Never", RecordShape::Enum(Vec::new()));
    let written = exports_module(&[], &[&never]);
    assert!(
        written.contains("{ match *self {} }")
            && written.contains("{ index => ::core::result::Result::Err(crate::__rydshift_wire::Malformed::Variant(index)) }"),
        "{written}"
    );
}

#[test]
fn what_is_written_into_a_module_is_one_line() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Owned],
    };
    let row = record("Row", RecordShape::Struct(Fields::Tuple(1)));
    let pulse = home("super::pulse", Safety::Safe);
    let functions = [Exported {
        export: "__rydshift_island_1",
        function: island_function("__rydshift_island_1"),
        crossing: &crossing,
        home: &pulse,
    }];
    assert!(!exports_module(&functions, &[&row]).contains('\n'));
}

#[test]
fn the_support_and_the_codec_are_the_sources_the_exports_name() {
    let support = support_module();
    assert!(support.starts_with("mod __rydshift_support {\n"));
    assert!(support.contains("pub fn guarded<") && support.contains("pub fn answered<"));
    assert!(support.ends_with('}'));
    let wire = wire_module();
    assert!(wire.starts_with("mod __rydshift_wire {\n"));
    for named in [
        "pub trait Encode",
        "pub trait Decode",
        "pub struct Input<",
        "pub fn finish(",
        "pub trait Lent<",
        "pub trait LentMut<",
        "pub enum Fault",
        "pub struct TooLong",
        "Variant(u32)",
        "pub fn encode_variant(",
        "pub fn decode_variant(",
    ] {
        assert!(wire.contains(named), "the codec has no `{named}`");
    }
    assert!(wire.ends_with('}'));
}

#[test]
fn what_the_host_reaches_of_the_support_is_exported_under_the_crate_s_key() {
    assert_eq!(
        entries_module("bin:tool"),
        "mod __rydshift_entries { #[unsafe(export_name = \"rydshift:bin:tool:outcome\")] pub extern \"C\" fn outcome() -> u32 { crate::__rydshift_support::outcome() } #[unsafe(export_name = \"rydshift:bin:tool:message\")] pub extern \"C\" fn message() -> *const u8 { crate::__rydshift_support::message() } #[unsafe(export_name = \"rydshift:bin:tool:message_length\")] pub extern \"C\" fn message_length() -> usize { crate::__rydshift_support::message_length() } #[unsafe(export_name = \"rydshift:bin:tool:input\")] pub extern \"C\" fn input(length: usize) -> *mut u8 { crate::__rydshift_support::input(length) } #[unsafe(export_name = \"rydshift:bin:tool:output\")] pub extern \"C\" fn output() -> *const u8 { crate::__rydshift_support::output() } #[unsafe(export_name = \"rydshift:bin:tool:output_length\")] pub extern \"C\" fn output_length() -> usize { crate::__rydshift_support::output_length() } }"
    );
    assert_eq!(
        entry_exports("lib:tool"),
        [
            "rydshift:lib:tool:outcome",
            "rydshift:lib:tool:message",
            "rydshift:lib:tool:message_length",
            "rydshift:lib:tool:input",
            "rydshift:lib:tool:output",
            "rydshift:lib:tool:output_length",
        ]
    );
}

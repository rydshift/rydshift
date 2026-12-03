//! The Rust written into a crate with islands, as text.

use std::path::{Path, PathBuf};

use super::{
    Copied, Exported, Released, entries_module, entry_exports, exports_module, support_module,
    wire_files, wire_module,
};
use crate::island::classification::{
    Access, Crossing, Fields, Given, Home, Lend, Place, Record, RecordShape, Safety,
};
use crate::island::home::{DirectParam, Scalar};
use crate::island::manifest::Position;
use crate::types::{FloatType, IntType};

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
        &[],
    )
}

#[test]
fn an_export_runs_its_function_guarded_and_names_it_through_the_module_above() {
    let crossing = Crossing::Direct {
        params: vec![
            DirectParam::Scalar(Scalar::Int(IntType::U8)),
            DirectParam::Scalar(Scalar::Float(FloatType::F64)),
        ],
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
        params: vec![DirectParam::Scalar(Scalar::Char)],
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
        exports_module(&functions, &[], &[]),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_1\")] pub extern \"C\" fn island_1() { crate::__rydshift_support::guarded(|| super::pulse()) } #[unsafe(export_name = \"__rydshift_island_2\")] pub extern \"C\" fn island_2(argument0: char) { crate::__rydshift_support::guarded(|| unsafe { super::r#match(argument0) }) } }"
    );
}

#[test]
fn a_slice_is_taken_as_where_its_elements_start_and_how_many_there_are() {
    let crossing = Crossing::Direct {
        params: vec![
            DirectParam::Slice(Scalar::Int(IntType::U8)),
            DirectParam::Scalar(Scalar::Char),
            DirectParam::SliceMut(Scalar::Char),
            DirectParam::Text,
        ],
        output: Some(Scalar::Int(IntType::Usize)),
    };
    let held = "each a value of its type laid out as Rust lays it out";
    assert_eq!(
        export(
            "__rydshift_island_5",
            &crossing,
            &home("super::measure", Safety::Unsafe)
        ),
        format!(
            "mod __rydshift_exports {{ use super::*; #[unsafe(export_name = \"__rydshift_island_5\")] pub extern \"C\" fn island_5(argument0_start: *const u8, argument0_length: usize, argument1: char, argument2_start: *mut char, argument2_length: usize, argument3_start: *const u8, argument3_length: usize) -> usize {{ crate::__rydshift_support::guarded(|| {{ \
             let argument0: &[u8] = if argument0_length == 0 {{ ::core::default::Default::default() }} else {{ /* SAFETY: the host hands where argument0_length elements it holds start, {held}, and changes none of them until the call returns. */ unsafe {{ ::core::slice::from_raw_parts(argument0_start, argument0_length) }} }}; \
             let argument2: &mut [char] = if argument2_length == 0 {{ ::core::default::Default::default() }} else {{ /* SAFETY: the host hands where argument2_length elements it holds start, {held}, and reaches none of them otherwise until the call returns. */ unsafe {{ ::core::slice::from_raw_parts_mut(argument2_start, argument2_length) }} }}; \
             let argument3: &str = if argument3_length == 0 {{ ::core::default::Default::default() }} else {{ /* SAFETY: the host hands where the argument3_length bytes of its text start, which are UTF-8 as its text is by construction, and changes none of them until the call returns. */ unsafe {{ ::core::str::from_utf8_unchecked(::core::slice::from_raw_parts(argument3_start, argument3_length)) }} }}; \
             unsafe {{ super::measure(argument0, argument1, argument2, argument3) }} }}) }} }}"
        )
    );
}

#[test]
fn an_export_in_bytes_holds_what_it_reads_and_hands_it_on_or_lends_it() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Owned, Lend::Lent],
        output: Given::Encoded,
    };
    assert_eq!(
        export(
            "__rydshift_island_4",
            &crossing,
            &home("<Counter as shapes::Shape>::label", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_4\")] pub extern \"C\" fn island_4() { crate::__rydshift_support::answered(|input, output| { let mut input = crate::__rydshift_wire::Input::new(input); let held0 = crate::__rydshift_wire::Decode::decode(&mut input)?; let held1 = crate::__rydshift_wire::Decode::decode(&mut input)?; input.finish()?; let answer = <Counter as shapes::Shape>::label(held0, crate::__rydshift_wire::lend::Lent::lend(&held1)); crate::__rydshift_wire::Encode::encode(&answer, output)?; ::core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

#[test]
fn what_a_function_is_lent_to_change_is_written_back_however_the_call_ends() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Changed, Lend::Lent],
        output: Given::Encoded,
    };
    assert_eq!(
        export(
            "__rydshift_island_6",
            &crossing,
            &home("super::push", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_6\")] pub extern \"C\" fn island_6() { crate::__rydshift_support::answered(|input, output| { let mut input = crate::__rydshift_wire::Input::new(input); let mut held0 = crate::__rydshift_wire::Decode::decode(&mut input)?; let held1 = crate::__rydshift_wire::Decode::decode(&mut input)?; input.finish()?; let outcome = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> ::core::result::Result<::std::vec::Vec<u8>, crate::__rydshift_wire::TooLong> { let answer = super::push(crate::__rydshift_wire::lend::LentMut::lend(&mut held0), crate::__rydshift_wire::lend::Lent::lend(&held1)); let mut written = ::std::vec::Vec::new(); crate::__rydshift_wire::Encode::encode(&answer, &mut written)?; ::core::result::Result::Ok(written) })); crate::__rydshift_wire::Encode::encode(&held0, output)?; match outcome { ::core::result::Result::Ok(written) => output.extend(written?), ::core::result::Result::Err(panic) => ::std::panic::resume_unwind(panic) } ::core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

#[test]
fn an_unsafe_function_in_bytes_is_called_in_an_unsafe_block() {
    let crossing = Crossing::Bytes {
        params: Vec::new(),
        output: Given::Encoded,
    };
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
        exports_module(&[], &[&named], &[]),
        "mod __rydshift_exports { use super::*; impl crate::__rydshift_wire::Encode for super::Row { fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), crate::__rydshift_wire::TooLong> { match self { Self { output: field0, r#type: field1 } => { crate::__rydshift_wire::Encode::encode(field0, output)?; crate::__rydshift_wire::Encode::encode(field1, output)?; ::core::result::Result::Ok(()) } } } } impl crate::__rydshift_wire::Decode for super::Row { fn decode(input: &mut crate::__rydshift_wire::Input<'_>) -> ::core::result::Result<Self, crate::__rydshift_wire::Malformed> { ::core::result::Result::Ok(Self { output: crate::__rydshift_wire::Decode::decode(input)?, r#type: crate::__rydshift_wire::Decode::decode(input)? }) } } }"
    );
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
fn what_is_written_into_a_module_is_one_line() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Owned],
        output: Given::Encoded,
    };
    let row = record("Row", RecordShape::Struct(Fields::Tuple(1)));
    let pulse = home("super::pulse", Safety::Safe);
    let functions = [Exported {
        export: "__rydshift_island_1",
        function: island_function("__rydshift_island_1"),
        crossing: &crossing,
        home: &pulse,
    }];
    assert!(!exports_module(&functions, &[&row], &[]).contains('\n'));
}

#[test]
fn the_support_and_the_codec_are_the_sources_the_exports_name() {
    let support = support_module();
    assert!(support.starts_with("mod __rydshift_support {\n"));
    assert!(support.contains("pub fn guarded<") && support.contains("pub fn answered<"));
    assert!(support.ends_with('}'));
    assert_eq!(wire_module(), "mod __rydshift_wire;");
    let files = wire_files(Path::new("/crate/src/lib.rs"));
    let file = |name: &str| {
        files
            .iter()
            .find(|file| file.path == Path::new("/crate/src/__rydshift_wire").join(name))
            .map(|file| file.source.as_str())
            .unwrap_or_default()
    };
    assert_eq!(files.len(), 4);
    for (name, named) in [
        ("mod.rs", "pub trait Encode"),
        ("mod.rs", "pub trait Decode"),
        ("mod.rs", "pub struct Input<"),
        ("mod.rs", "pub fn finish("),
        ("mod.rs", "pub enum Fault"),
        ("mod.rs", "pub struct TooLong"),
        ("mod.rs", "Variant(u32)"),
        ("mod.rs", "pub fn encode_variant("),
        ("mod.rs", "pub fn decode_variant("),
        ("mod.rs", "pub mod format;"),
        ("mod.rs", "pub mod handle;"),
        ("format.rs", "pub struct Spec("),
        ("format.rs", "pub fn formatter<"),
        ("mod.rs", "pub mod lend;"),
        ("lend.rs", "pub trait Lent<"),
        ("lend.rs", "pub trait LentMut<"),
        ("mod.rs", "pub mod ordered;"),
        ("mod.rs", "pub mod paths;"),
        ("paths.rs", "impl<'held> Lent<'held> for &'held Path {"),
        (
            "ordered.rs",
            "impl<Key: Decode + Ord, Value: Decode> Decode for BTreeMap<",
        ),
        ("handle.rs", "pub struct Address("),
        ("handle.rs", "pub fn give<"),
        ("handle.rs", "pub fn show<"),
        ("handle.rs", "pub unsafe fn take<"),
        ("handle.rs", "pub unsafe fn borrow<"),
        ("handle.rs", "pub unsafe fn borrow_mut<"),
        ("handle.rs", "pub unsafe fn release<"),
    ] {
        assert!(file(name).contains(named), "`{name}` has no `{named}`");
    }
}

#[test]
fn a_value_the_island_keeps_is_handed_on_by_its_handle_and_given_back_as_one() {
    let crossing = Crossing::Bytes {
        params: vec![
            Lend::Handle(Access::Moved),
            Lend::Handle(Access::Shared),
            Lend::Handle(Access::Mutable),
        ],
        output: Given::Option(Box::new(Given::Handle)),
    };
    assert_eq!(
        export(
            "__rydshift_island_3",
            &crossing,
            &home("super::merge", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_3\")] pub extern \"C\" fn island_3() { crate::__rydshift_support::answered(|input, output| { let mut input = crate::__rydshift_wire::Input::new(input); let held0: crate::__rydshift_wire::handle::Address = crate::__rydshift_wire::Decode::decode(&mut input)?; let held1: crate::__rydshift_wire::handle::Address = crate::__rydshift_wire::Decode::decode(&mut input)?; let held2: crate::__rydshift_wire::handle::Address = crate::__rydshift_wire::Decode::decode(&mut input)?; input.finish()?; let answer = super::merge(unsafe { crate::__rydshift_wire::handle::take(held0) }, unsafe { crate::__rydshift_wire::handle::borrow(held1) }, unsafe { crate::__rydshift_wire::handle::borrow_mut(held2) }); match answer { ::core::option::Option::None => { crate::__rydshift_wire::Encode::encode(&0_u8, output)?; } ::core::option::Option::Some(given0) => { crate::__rydshift_wire::Encode::encode(&1_u8, output)?; crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::give(given0), output)?; } } ::core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

#[test]
fn a_copy_of_a_kept_value_is_read_where_the_host_keeps_holding_it() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Handle(Access::Copied)],
        output: Given::Encoded,
    };
    let written = export(
        "__rydshift_island_5",
        &crossing,
        &home("super::is", Safety::Safe),
    );
    assert!(
        written.contains("super::is(*unsafe { crate::__rydshift_wire::handle::borrow(held0) })"),
        "{written}"
    );
}

#[test]
fn either_side_of_a_result_is_given_as_it_crosses() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Handle(Access::Shared)],
        output: Given::Result(
            Box::new(Given::Shown),
            Box::new(Given::Option(Box::new(Given::Encoded))),
        ),
    };
    let written = export(
        "__rydshift_island_8",
        &crossing,
        &home("super::find", Safety::Safe),
    );
    assert!(
        written.contains("match answer { ::core::result::Result::Ok(given0) => { crate::__rydshift_wire::Encode::encode(&0_u8, output)?; crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::show(given0), output)?; } ::core::result::Result::Err(given0) => { crate::__rydshift_wire::Encode::encode(&1_u8, output)?; match given0 { ::core::option::Option::None => { crate::__rydshift_wire::Encode::encode(&0_u8, output)?; } ::core::option::Option::Some(given1) => { crate::__rydshift_wire::Encode::encode(&1_u8, output)?; crate::__rydshift_wire::Encode::encode(&given1, output)?; } } } } "),
        "{written}"
    );
}

#[test]
fn a_value_the_host_lets_go_of_is_dropped_in_the_island() {
    assert_eq!(
        exports_module(
            &[],
            &[],
            &[Released {
                export: "rydshift:lib:buffers:drop:2",
                function: "drop_2".to_owned(),
                name: "Buffer",
                lifetimes: 0,
                copied: None,
            }]
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"rydshift:lib:buffers:drop:2\")] pub extern \"C\" fn drop_2(address: usize) { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::handle::release::<super::Buffer>(crate::__rydshift_wire::handle::Address(address)) }) } }"
    );
}

#[test]
fn a_value_that_borrows_is_dropped_with_its_lifetimes_elided() {
    let written = exports_module(
        &[],
        &[],
        &[Released {
            export: "rydshift:lib:readers:drop:3",
            function: "drop_3".to_owned(),
            name: "Reader",
            lifetimes: 2,
            copied: None,
        }],
    );
    assert!(
        written.contains("release::<super::Reader<'_, '_>>("),
        "{written}"
    );
}

#[test]
fn a_value_of_a_copy_type_is_copied_into_a_box_of_its_own() {
    let written = exports_module(
        &[],
        &[],
        &[Released {
            export: "rydshift:lib:starts:drop:4",
            function: "drop_4".to_owned(),
            name: "Start",
            lifetimes: 0,
            copied: Some(Copied {
                export: "rydshift:lib:starts:copy:4",
                function: "copy_4".to_owned(),
            }),
        }],
    );
    assert!(
        written.contains("#[unsafe(export_name = \"rydshift:lib:starts:copy:4\")] pub extern \"C\" fn copy_4(address: usize) -> usize { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::handle::give(*crate::__rydshift_wire::handle::borrow::<super::Start>(crate::__rydshift_wire::handle::Address(address))) }.0) }"),
        "{written}"
    );
}

#[test]
fn what_the_host_reaches_of_the_support_is_exported_under_the_crate_s_key() {
    assert_eq!(
        entries_module("bin:tool"),
        "mod __rydshift_entries { #[unsafe(export_name = \"rydshift:bin:tool:outcome\")] pub extern \"C\" fn outcome() -> u32 { crate::__rydshift_support::outcome() } #[unsafe(export_name = \"rydshift:bin:tool:message\")] pub extern \"C\" fn message() -> *const u8 { crate::__rydshift_support::message() } #[unsafe(export_name = \"rydshift:bin:tool:message_length\")] pub extern \"C\" fn message_length() -> usize { crate::__rydshift_support::message_length() } #[unsafe(export_name = \"rydshift:bin:tool:location_file\")] pub extern \"C\" fn location_file() -> *const u8 { crate::__rydshift_support::location_file() } #[unsafe(export_name = \"rydshift:bin:tool:location_file_length\")] pub extern \"C\" fn location_file_length() -> usize { crate::__rydshift_support::location_file_length() } #[unsafe(export_name = \"rydshift:bin:tool:location_line\")] pub extern \"C\" fn location_line() -> u32 { crate::__rydshift_support::location_line() } #[unsafe(export_name = \"rydshift:bin:tool:location_column\")] pub extern \"C\" fn location_column() -> u32 { crate::__rydshift_support::location_column() } #[unsafe(export_name = \"rydshift:bin:tool:input\")] pub extern \"C\" fn input(length: usize) -> *mut u8 { crate::__rydshift_support::input(length) } #[unsafe(export_name = \"rydshift:bin:tool:output\")] pub extern \"C\" fn output() -> *const u8 { crate::__rydshift_support::output() } #[unsafe(export_name = \"rydshift:bin:tool:output_length\")] pub extern \"C\" fn output_length() -> usize { crate::__rydshift_support::output_length() } #[unsafe(export_name = \"rydshift:bin:tool:write_out\")] pub extern \"C\" fn write_out() -> () { crate::__rydshift_support::write_out() } #[unsafe(export_name = \"rydshift:bin:tool:flush_out\")] pub extern \"C\" fn flush_out() -> () { crate::__rydshift_support::flush_out() } #[unsafe(export_name = \"rydshift:bin:tool:name_thread\")] pub extern \"C\" fn name_thread() -> () { crate::__rydshift_support::name_thread() } #[unsafe(export_name = \"rydshift:bin:tool:end_main_thread\")] pub extern \"C\" fn end_main_thread() -> () { crate::__rydshift_support::end_main_thread() } }"
    );
    assert_eq!(
        entry_exports("lib:tool"),
        [
            "rydshift:lib:tool:outcome",
            "rydshift:lib:tool:message",
            "rydshift:lib:tool:message_length",
            "rydshift:lib:tool:location_file",
            "rydshift:lib:tool:location_file_length",
            "rydshift:lib:tool:location_line",
            "rydshift:lib:tool:location_column",
            "rydshift:lib:tool:input",
            "rydshift:lib:tool:output",
            "rydshift:lib:tool:output_length",
            "rydshift:lib:tool:write_out",
            "rydshift:lib:tool:flush_out",
            "rydshift:lib:tool:name_thread",
            "rydshift:lib:tool:end_main_thread",
        ]
    );
}

#[test]
fn a_lent_formatter_writes_into_text_the_export_gives_back_however_the_call_ends() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Handle(Access::Shared), Lend::Formatter],
        output: Given::Encoded,
    };
    let written = export(
        "__rydshift_island_7",
        &crossing,
        &home("<super::Cell as ::core::fmt::Debug>::fmt", Safety::Safe),
    );
    assert!(
        written.contains("let held1: crate::__rydshift_wire::format::Spec = crate::__rydshift_wire::Decode::decode(&mut input)?; let mut written1 = ::std::string::String::new(); let mut formatter1 = held1.formatter(&mut written1); ")
            && written.contains("let answer = <super::Cell as ::core::fmt::Debug>::fmt(unsafe { crate::__rydshift_wire::handle::borrow(held0) }, &mut formatter1); ")
            && written.contains("})); crate::__rydshift_wire::Encode::encode(written1.as_str(), output)?; match outcome {"),
        "{written}"
    );
}

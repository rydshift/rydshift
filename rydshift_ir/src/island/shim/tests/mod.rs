//! The Rust written into a crate with islands, as text.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{
    Exported, codecs_module, entries_module, entry_exports, exports_module, support_module,
    wire_files, wire_module,
};
use crate::island::classification::crossing::{Access, Crossing, Given, HeldFor, Lend};
use crate::island::classification::homes::{Home, Place, Safety};
use crate::island::classification::proxies::Proxies;
use crate::island::classification::records::{
    Fields, Record, RecordCodec, RecordCrossing, RecordShape, Ways,
};
use crate::island::home::{DirectParam, Scalar};
use crate::island::manifest::Position;
use crate::types::{FloatType, IntType};

/// The proxies of a function that is not generic.
static NO_PROXIES: Proxies = Proxies {
    lifetimes: Vec::new(),
    slots: Vec::new(),
    mentions: Vec::new(),
};

fn place() -> Place {
    Place {
        file: PathBuf::from("lib.rs"),
        position: Position::End,
    }
}

fn home(function: &str, safety: Safety) -> Home {
    Home {
        relay: Default::default(),
        place: place(),
        function: function.to_owned(),
        safety,
    }
}

mod bridged;
mod kept;
mod lent;
mod payloads;
mod proxies;
mod records;
mod rooted;

fn record(name: &str, shape: RecordShape) -> Record {
    Record {
        relay: Default::default(),
        name: format!("super::{name}"),
        parameters: Vec::new(),
        bounds: Vec::new(),
        through: Vec::new(),
        relays: BTreeSet::new(),
        run_lived: BTreeSet::new(),
        lasting: false,
        place: place(),
        codec: RecordCodec::Fields {
            shape,
            crossing: RecordCrossing::Bytes { ways: Ways::Both },
        },
        uses: BTreeSet::new(),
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
            proxies: &NO_PROXIES,
        }],
        &[], &Declaring::named(),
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
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_7\")] pub extern \"C\" fn island_7(argument0: u8, argument1: f64) -> bool { crate::__rydshift_support::guarded(|| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); super::mix(argument0, argument1) }) } }"
    );
}

#[test]
fn an_export_says_where_it_calls_a_function_that_tracks_its_caller() {
    let crossing = Crossing::Direct {
        params: vec![DirectParam::Scalar(Scalar::Int(IntType::U8))],
        output: None,
    };
    let tracked = Home {
        located: Located::Caller,
        ..home("super::checked", Safety::Unsafe)
    };
    assert_eq!(
        export("__rydshift_island_8", &crossing, &tracked),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_8\")] pub extern \"C\" fn island_8(argument0: u8) { crate::__rydshift_support::guarded(|| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); { crate::__rydshift_support::tracked(crate::__rydshift_extern_core::panic::Location::caller()); unsafe { super::checked(argument0) } } }) } }"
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
            proxies: &NO_PROXIES,
        },
        Exported {
            export: "__rydshift_island_2",
            function: island_function("__rydshift_island_2"),
            crossing: &letter,
            home: &poke,
            proxies: &NO_PROXIES,
        },
    ];
    assert_eq!(
        exports_module(&functions, &[], &Declaring::named()),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_1\")] pub extern \"C\" fn island_1() { crate::__rydshift_support::guarded(|| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); super::pulse() }) } #[unsafe(export_name = \"__rydshift_island_2\")] pub extern \"C\" fn island_2(argument0: char) { crate::__rydshift_support::guarded(|| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); unsafe { super::r#match(argument0) } }) } }"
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
            "mod __rydshift_exports {{ use super::*; #[unsafe(export_name = \"__rydshift_island_5\")] pub extern \"C\" fn island_5(argument0_start: *const u8, argument0_length: usize, argument1: char, argument2_start: *mut char, argument2_length: usize, argument3_start: *const u8, argument3_length: usize) -> usize {{ crate::__rydshift_support::guarded(|| {{ let _kept = crate::__rydshift_wire::kept::Frame::enter(); \
             let argument0: &[u8] = if argument0_length == 0 {{ crate::__rydshift_extern_core::default::Default::default() }} else {{ /* SAFETY: the host hands where argument0_length elements it holds start, {held}, and changes none of them until the call returns. */ unsafe {{ crate::__rydshift_extern_core::slice::from_raw_parts(argument0_start, argument0_length) }} }}; \
             let argument2: &mut [char] = if argument2_length == 0 {{ crate::__rydshift_extern_core::default::Default::default() }} else {{ /* SAFETY: the host hands where argument2_length elements it holds start, {held}, and reaches none of them otherwise until the call returns. */ unsafe {{ crate::__rydshift_extern_core::slice::from_raw_parts_mut(argument2_start, argument2_length) }} }}; \
             let argument3: &str = if argument3_length == 0 {{ crate::__rydshift_extern_core::default::Default::default() }} else {{ /* SAFETY: the host hands where the argument3_length bytes of its text start, which are UTF-8 as its text is by construction, and changes none of them until the call returns. */ unsafe {{ crate::__rydshift_extern_core::str::from_utf8_unchecked(crate::__rydshift_extern_core::slice::from_raw_parts(argument3_start, argument3_length)) }} }}; \
             unsafe {{ super::measure(argument0, argument1, argument2, argument3) }} }}) }} }}"
        )
    );
}

#[test]
fn an_export_in_bytes_holds_what_it_reads_and_hands_it_on_or_lends_it() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Owned, lent(false, HeldFor::Call)],
        output: Given::ENCODED,
    };
    assert_eq!(
        export(
            "__rydshift_island_4",
            &crossing,
            &home("<Counter as shapes::Shape>::label", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_4\")] pub extern \"C\" fn island_4() { crate::__rydshift_support::answered(|input, output| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); let mut input = crate::__rydshift_wire::Input::new(input); let held0 = crate::__rydshift_wire::Decode::decode(&mut input)?; let held1 = crate::__rydshift_wire::lend::Held::new(); let lent1 = input.giving_up(|input| crate::__rydshift_wire::lend::Lent::lend(input, &held1))?; input.finish()?; let answer = <Counter as shapes::Shape>::label(held0, lent1); crate::__rydshift_wire::Give::give(answer, output)?; crate::__rydshift_extern_core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

/// How a parameter that borrows is lent.
fn lent(changed: bool, held: HeldFor) -> Lend {
    Lend::Lent { changed, held }
}

#[test]
fn what_is_lent_is_held_for_as_long_as_it_may_be_borrowed() {
    let crossing = Crossing::Bytes {
        params: vec![lent(false, HeldFor::Values), lent(false, HeldFor::Run)],
        output: Given::ENCODED,
    };
    let written = export(
        "__rydshift_island_5",
        &crossing,
        &home("super::read", Safety::Safe),
    );
    for expected in [
        "let held0 = unsafe { crate::__rydshift_wire::kept::keep_shared(crate::__rydshift_wire::lend::Held::answered()) }; let lent0 = input.giving_up(|input| crate::__rydshift_wire::lend::Lent::lend(input, held0))?; ",
        "let held1 = crate::__rydshift_wire::lend::Held::for_the_run(); let lent1 = input.giving_up(|input| crate::__rydshift_wire::lend::Lent::lend(input, held1))?; ",
        "let answer = super::read(lent0, lent1); ",
    ] {
        assert!(written.contains(expected), "{expected}\n{written}");
    }
}

#[test]
fn what_a_function_is_lent_to_change_is_written_back_however_the_call_ends() {
    let crossing = Crossing::Bytes {
        params: vec![lent(true, HeldFor::Call), lent(false, HeldFor::Call)],
        output: Given::ENCODED,
    };
    assert_eq!(
        export(
            "__rydshift_island_6",
            &crossing,
            &home("super::push", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_6\")] pub extern \"C\" fn island_6() { crate::__rydshift_support::answered(|input, output| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); let mut input = crate::__rydshift_wire::Input::new(input); let held0 = crate::__rydshift_wire::lend::Held::new(); let lent0 = input.giving_up(|input| crate::__rydshift_wire::lend::Lent::lend(input, &held0))?; let held1 = crate::__rydshift_wire::lend::Held::new(); let lent1 = input.giving_up(|input| crate::__rydshift_wire::lend::Lent::lend(input, &held1))?; input.finish()?; let outcome = crate::__rydshift_extern_std::panic::catch_unwind(crate::__rydshift_extern_std::panic::AssertUnwindSafe(|| -> crate::__rydshift_extern_core::result::Result<crate::__rydshift_extern_std::vec::Vec<u8>, crate::__rydshift_wire::TooLong> { let answer = super::push(lent0, lent1); let mut written = crate::__rydshift_extern_std::vec::Vec::new(); crate::__rydshift_wire::Give::give(answer, &mut written)?; crate::__rydshift_extern_core::result::Result::Ok(written) })); held0.give_back(output)?; match outcome { crate::__rydshift_extern_core::result::Result::Ok(written) => output.extend(written?), crate::__rydshift_extern_core::result::Result::Err(panic) => crate::__rydshift_extern_std::panic::resume_unwind(panic) } crate::__rydshift_extern_core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

#[test]
fn an_unsafe_function_in_bytes_is_called_in_an_unsafe_block() {
    let crossing = Crossing::Bytes {
        params: Vec::new(),
        output: Given::ENCODED,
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
fn what_is_written_into_a_module_is_one_line() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Owned],
        output: Given::ENCODED,
    };
    let row = record("Row", RecordShape::Struct(Fields::Tuple(1)));
    let pulse = home("super::pulse", Safety::Safe);
    let functions = [Exported {
        export: "__rydshift_island_1",
        function: island_function("__rydshift_island_1"),
        crossing: &crossing,
        home: &pulse,
        proxies: &NO_PROXIES,
    }];
    assert!(!exports_module(&functions, &[]).contains('\n'));
    assert!(!codecs_module(&[&row]).contains('\n'));
}

#[test]
fn the_support_and_the_codec_are_the_sources_the_exports_name() {
    let support = support_module();
    assert!(support.starts_with("mod __rydshift_support {\n"));
    assert!(support.contains("pub fn guarded<") && support.contains("pub fn answered<"));
    assert!(support.ends_with('}'));
    assert_eq!(wire_module(), "#[doc(hidden)] pub mod __rydshift_wire;");
    let files = wire_files(Path::new("/crate/src/lib.rs"), &BTreeSet::from([9, 12]));
    let file = |name: &str| {
        files
            .iter()
            .find(|file| file.path == Path::new("/crate/src/__rydshift_wire").join(name))
            .map(|file| file.source.as_str())
            .unwrap_or_default()
    };
    assert_eq!(files.len(), 45);
    for (name, named) in [
        ("mod.rs", "pub trait Encode"),
        ("mod.rs", "pub mod cells;"),
        ("cells.rs", "pub fn answer_cell("),
        ("cells/kinds.rs", "for RefCell<Value>"),
        ("cells/walk.rs", "pub struct Walker"),
        ("mod.rs", "pub mod homes;"),
        ("homes.rs", "pub struct Home"),
        ("shared/link.rs", "struct Link<"),
        ("shared/weak.rs", "Decode for Weak<Value>"),
        ("mod.rs", "pub mod give;"),
        ("give.rs", "pub trait Give"),
        ("mod.rs", "pub mod forget;"),
        ("forget.rs", "pub trait Forget"),
        ("mod.rs", "pub mod payload;"),
        ("payload.rs", "pub struct Payload"),
        ("mod.rs", "pub mod interned;"),
        ("interned.rs", "impl Decode for &str"),
        ("mod.rs", "pub mod proxy;"),
        ("proxy.rs", "pub struct Held"),
        ("mod.rs", "pub mod places;"),
        ("places.rs", "pub struct Place"),
        ("mod.rs", "pub mod lent_out;"),
        ("lent_out.rs", "pub struct LentOut"),
        ("mod.rs", "pub mod lend;"),
        ("lend.rs", "pub trait Lent<'held>"),
        ("mod.rs", "pub mod lent_parts;"),
        ("lent_parts.rs", "impl<'held"),
        ("mod.rs", "pub mod kept;"),
        ("kept.rs", "pub unsafe fn keep<"),
        ("mod.rs", "pub mod island_values;"),
        ("island_values.rs", "pub fn type_entry<"),
        ("mod.rs", "pub mod gathered;"),
        ("gathered.rs", "pub struct Gathered"),
        ("mod.rs", "pub trait Decode"),
        ("input.rs", "pub struct Input<"),
        ("input.rs", "pub fn finish("),
        ("mod.rs", "pub enum Fault"),
        ("mod.rs", "pub struct TooLong"),
        ("mod.rs", "Variant(u32)"),
        ("mod.rs", "pub fn encode_variant("),
        ("mod.rs", "pub fn decode_variant("),
        ("mod.rs", "pub mod format;"),
        ("mod.rs", "pub mod handle;"),
        ("format.rs", "pub struct Spec("),
        ("format.rs", "pub fn formatter<"),
        ("mod.rs", "pub mod boxed;"),
        ("boxed.rs", "impl Decode for Box<str> {"),
        ("io.rs", "impl Decode for io::Error {"),
        ("error.rs", "pub struct HostError {"),
        ("messages.rs", "pub fn simple_message("),
        ("mod.rs", "pub mod lend;"),
        ("lend.rs", "pub trait Lent<'held>"),
        ("mod.rs", "#[cfg(rydshift_tables)]\npub mod ordered;"),
        ("mod.rs", "pub mod wrapped;"),
        ("sequences.rs", "for LinkedList<Element>"),
        ("sequences/deque.rs", "for VecDeque<Element>"),
        ("tuples.rs", "Field8 field8 8) }"),
        ("tuples.rs", "Field11 field11 11) }"),
        ("mod.rs", "pub mod paths;"),
        ("mod.rs", "pub mod exit_code;"),
        ("exit_code.rs", "impl Decode for ExitCode {"),
        ("mod.rs", "#[cfg(rydshift_tables)]\npub mod hashed;"),
        ("hashed.rs", "impl Decode for RandomState {"),
        ("paths.rs", "impl<'held> Lent<'held> for &'held Path {"),
        (
            "ordered.rs",
            "impl<Key: Decode, Value: Decode> Decode for BTreeMap<",
        ),
    );
    assert!(
        written.contains("let held1: crate::__rydshift_wire::format::Spec = crate::__rydshift_wire::Decode::decode(&mut input)?; let mut written1 = crate::__rydshift_extern_std::string::String::new(); let mut formatter1 = held1.formatter(&mut written1); ")
            && written.contains("let answer = <super::Cell as crate::__rydshift_extern_core::fmt::Debug>::fmt(unsafe { crate::__rydshift_wire::handle::borrow_placed(held0) }, &mut formatter1); ")
            && written.contains("})); crate::__rydshift_wire::Encode::encode(written1.as_str(), output)?; match outcome {"),
        "{written}"
    );
}

#[test]
fn what_the_host_reaches_of_the_support_is_exported_under_the_crate_s_key() {
    assert_eq!(
        entries_module("bin:tool"),
        "mod __rydshift_entries { #[unsafe(export_name = \"rydshift:bin:tool:outcome\")] pub extern \"C\" fn outcome() -> u32 { crate::__rydshift_support::outcome() } #[unsafe(export_name = \"rydshift:bin:tool:message\")] pub extern \"C\" fn message() -> *const u8 { crate::__rydshift_support::message() } #[unsafe(export_name = \"rydshift:bin:tool:message_length\")] pub extern \"C\" fn message_length() -> usize { crate::__rydshift_support::message_length() } #[unsafe(export_name = \"rydshift:bin:tool:location_file\")] pub extern \"C\" fn location_file() -> *const u8 { crate::__rydshift_support::location_file() } #[unsafe(export_name = \"rydshift:bin:tool:location_file_length\")] pub extern \"C\" fn location_file_length() -> usize { crate::__rydshift_support::location_file_length() } #[unsafe(export_name = \"rydshift:bin:tool:location_line\")] pub extern \"C\" fn location_line() -> u32 { crate::__rydshift_support::location_line() } #[unsafe(export_name = \"rydshift:bin:tool:location_column\")] pub extern \"C\" fn location_column() -> u32 { crate::__rydshift_support::location_column() } #[unsafe(export_name = \"rydshift:bin:tool:program_panic\")] pub extern \"C\" fn program_panic() -> u64 { crate::__rydshift_support::program_panic() } #[unsafe(export_name = \"rydshift:bin:tool:input\")] pub extern \"C\" fn input(length: usize) -> *mut u8 { crate::__rydshift_support::input(length) } #[unsafe(export_name = \"rydshift:bin:tool:output\")] pub extern \"C\" fn output() -> *const u8 { crate::__rydshift_support::output() } #[unsafe(export_name = \"rydshift:bin:tool:output_length\")] pub extern \"C\" fn output_length() -> usize { crate::__rydshift_support::output_length() } #[unsafe(export_name = \"rydshift:bin:tool:write_out\")] pub extern \"C\" fn write_out() -> () { crate::__rydshift_support::write_out() } #[unsafe(export_name = \"rydshift:bin:tool:flush_out\")] pub extern \"C\" fn flush_out() -> () { crate::__rydshift_support::flush_out() } #[unsafe(export_name = \"rydshift:bin:tool:name_thread\")] pub extern \"C\" fn name_thread() -> () { crate::__rydshift_support::name_thread() } #[unsafe(export_name = \"rydshift:bin:tool:end_main_thread\")] pub extern \"C\" fn end_main_thread() -> () { crate::__rydshift_support::end_main_thread() } #[unsafe(export_name = \"rydshift:bin:tool:error_format\")] pub extern \"C\" fn error_format() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_format(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:error_source\")] pub extern \"C\" fn error_source() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_source(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:error_description\")] pub extern \"C\" fn error_description() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_description(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:error_cause\")] pub extern \"C\" fn error_cause() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_cause(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:error_release\")] pub extern \"C\" fn error_release(address: usize) { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::error::release(crate::__rydshift_wire::handle::Address(address)) }) } #[unsafe(export_name = \"rydshift:bin:tool:cell_act\")] pub extern \"C\" fn cell_act() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::cells::answer_cell(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:cell_news\")] pub extern \"C\" fn cell_news() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::cells::answer_news(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:shared_hold\")] pub extern \"C\" fn shared_hold() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_hold(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:shared_counts\")] pub extern \"C\" fn shared_counts() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_counts(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:shared_upgrade\")] pub extern \"C\" fn shared_upgrade() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_upgrade(input, output)) } }"
    );
    assert!(
        written.starts_with("pub(crate) mod __rydshift_copied_3 { use super::*; pub(crate) extern \"C\" fn island_7(argument0: u32) -> u32 {"),
        "{written}"
    );
    assert!(!written.contains("export_name"), "{written}");
    let place = |file: &str| Place {
        file: PathBuf::from(file),
        position: Position::End,
    };
    let relay = Relay(vec![
        (place("shared.rs"), "inner".to_owned()),
        (place("lib.rs"), "first".to_owned()),
    ]);
    let relays = declaring.relays(&relay, 3);
    let sources: Vec<&str> = relays.iter().map(|injection| injection.source.as_str()).collect();
    assert_eq!(
        sources,
        [
            " pub(crate) mod __rydshift_reach_3 { pub(crate) use super::inner::__rydshift_copied_3::island_7; } ",
            " mod __rydshift_relays_3 { #[unsafe(export_name = \"__rydshift_island_7\")] pub extern \"C\" fn island_7(argument0: u32) -> u32 { super::first::__rydshift_reach_3::island_7(argument0) } } ",
        ]
    );
}

#[test]
fn the_exports_of_a_block_are_its_items_inside_an_anonymous_constant() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Owned],
        output: Given::ENCODED,
    };
    let home = home("doubled", Safety::Safe);
    let written = exports_module(
        &[Exported {
            export: "__rydshift_island_2",
            function: island_function("__rydshift_island_2"),
            crossing: &crossing,
            order: &DECLARED,
            home: &home,
            proxies: &NO_PROXIES,
        }],
        &[],
        &Declaring::block(),
    );
    assert!(
        written.starts_with("const _: () = { #[unsafe(export_name = \"__rydshift_island_2\")] pub extern \"C\" fn island_2() {"),
        "{written}"
    );
    assert!(written.ends_with("};"), "{written}");
    assert!(written.contains("let answer = doubled(held0); "), "{written}");
    assert!(!written.contains("super::"), "{written}");
}

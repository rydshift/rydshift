//! The Rust written into a crate with islands, as text.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::{Declaring, Exported, codecs_module, exports_module};
use crate::island::classification::crossing::{Access, Crossing, Given, HeldFor, Lend, LentValues};
use crate::island::classification::homes::{Home, Located, Place, Relay, Safety};
use crate::island::classification::proxies::Proxies;
use crate::island::classification::records::{
    Fields, Record, RecordCodec, RecordCrossing, RecordShape, Ways,
};
use crate::island::home::{DirectParam, ReadOrder, Scalar};
use crate::island::manifest::Position;
use crate::types::{FloatType, IntType};

/// The proxies of a function that is not generic.
static NO_PROXIES: Proxies = Proxies {
    lifetimes: Vec::new(),
    slots: Vec::new(),
    mentions: Vec::new(),
    visibility: String::new(),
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
        located: Located::Own,
    }
}

mod addressed;
mod bridged;
mod kept;
mod lent;
mod payloads;
mod proxies;
mod records;
mod rooted;
mod sources;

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
/// The order of a function whose parameters are read as they are declared.
pub(super) static DECLARED: ReadOrder = ReadOrder(Vec::new());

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
            order: &DECLARED,
            home,
            proxies: &NO_PROXIES,
            lent_values: LentValues::Copied,
        }],
        &[],
        &Declaring::named(),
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
            order: &DECLARED,
            home: &pulse,
            proxies: &NO_PROXIES,
            lent_values: LentValues::Copied,
        },
        Exported {
            export: "__rydshift_island_2",
            function: island_function("__rydshift_island_2"),
            crossing: &letter,
            order: &DECLARED,
            home: &poke,
            proxies: &NO_PROXIES,
            lent_values: LentValues::Copied,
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
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_6\")] pub extern \"C\" fn island_6() { crate::__rydshift_support::answered(|input, output| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); let mut input = crate::__rydshift_wire::Input::new(input); let held0 = crate::__rydshift_wire::lend::Held::new(); let lent0 = input.giving_up(|input| crate::__rydshift_wire::lend::Lent::lend(input, &held0))?; let held1 = crate::__rydshift_wire::lend::Held::new(); let lent1 = input.giving_up(|input| crate::__rydshift_wire::lend::Lent::lend(input, &held1))?; let _homes = crate::__rydshift_wire::lend::Homes([&held0, &held1]); input.finish()?; let outcome = crate::__rydshift_extern_std::panic::catch_unwind(crate::__rydshift_extern_std::panic::AssertUnwindSafe(|| -> crate::__rydshift_extern_core::result::Result<crate::__rydshift_extern_std::vec::Vec<u8>, crate::__rydshift_wire::TooLong> { let answer = super::push(lent0, lent1); let mut written = crate::__rydshift_extern_std::vec::Vec::new(); crate::__rydshift_wire::Give::give(answer, &mut written)?; crate::__rydshift_extern_core::result::Result::Ok(written) })); held0.give_back(output)?; match outcome { crate::__rydshift_extern_core::result::Result::Ok(written) => output.extend(written?), crate::__rydshift_extern_core::result::Result::Err(panic) => crate::__rydshift_extern_std::panic::resume_unwind(panic) } crate::__rydshift_extern_core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

/// The one export written for a function with `crossing` whose answer says where the shared
/// references it gives back to what it was lent refer.
fn placing_lent_values(crossing: &Crossing) -> String {
    exports_module(
        &[Exported {
            export: "__rydshift_island_8",
            function: island_function("__rydshift_island_8"),
            crossing,
            order: &DECLARED,
            home: &home("super::farther", Safety::Safe),
            proxies: &NO_PROXIES,
            lent_values: LentValues::Placed,
        }],
        &[],
        &Declaring::named(),
    )
}

#[test]
fn an_answer_that_places_lent_values_says_after_it_where_its_references_refer() {
    let wire = "crate::__rydshift_wire";
    let crossing = Crossing::Bytes {
        params: vec![lent(false, HeldFor::Call)],
        output: Given::ENCODED,
    };
    let written = placing_lent_values(&crossing);
    for expected in [
        format!(
            "let _kept = {wire}::kept::Frame::enter(); let _lent_values = {wire}::lent_values::Frame::enter(input); let mut input = "
        ),
        format!(
            "let answer = super::farther(lent0); {wire}::lent_values::answering(output, |answered| -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {wire}::Give::give(answer, answered)?; crate::__rydshift_extern_core::result::Result::Ok(()) }})?; {wire}::lent_values::write_given(output, 0)?; "
        ),
    ] {
        assert!(written.contains(&expected), "{expected}\n{written}");
    }
    // Written apart from what the call changed, the answer says where it is once after it.
    let crossing = Crossing::Bytes {
        params: vec![lent(true, HeldFor::Call), lent(false, HeldFor::Call)],
        output: Given::ENCODED,
    };
    let written = placing_lent_values(&crossing);
    for expected in [
        format!(
            "let mut written = crate::__rydshift_extern_std::vec::Vec::new(); {wire}::lent_values::answering(&mut written, |answered| "
        ),
        format!(
            "crate::__rydshift_extern_core::result::Result::Ok(written) => {{ let answered_at = output.len(); output.extend(written?); {wire}::lent_values::write_given(output, answered_at)?; }}, "
        ),
    ] {
        assert!(written.contains(&expected), "{expected}\n{written}");
    }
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
        order: &DECLARED,
        home: &pulse,
        proxies: &NO_PROXIES,
        lent_values: LentValues::Copied,
    }];
    assert!(!exports_module(&functions, &[], &Declaring::named()).contains('\n'));
    assert!(!codecs_module(&[&row]).contains('\n'));
}

#[test]
fn a_lent_formatter_writes_into_text_the_export_gives_back_however_the_call_ends() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Handle(Access::Shared), Lend::Formatter],
        output: Given::ENCODED,
    };
    let written = export(
        "__rydshift_island_7",
        &crossing,
        &home(
            "<super::Cell as crate::__rydshift_extern_core::fmt::Debug>::fmt",
            Safety::Safe,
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
fn an_export_reads_its_parameters_in_its_order_and_hands_them_on_in_their_own() {
    let crossing = Crossing::Bytes {
        params: vec![lent(false, HeldFor::Call), lent(true, HeldFor::Call)],
        output: Given::ENCODED,
    };
    let home = home("super::beside", Safety::Safe);
    let order = ReadOrder(vec![1, 0]);
    let written = exports_module(
        &[Exported {
            export: "__rydshift_island_9",
            function: island_function("__rydshift_island_9"),
            crossing: &crossing,
            order: &order,
            home: &home,
            proxies: &NO_PROXIES,
            lent_values: LentValues::Copied,
        }],
        &[],
        &Declaring::named(),
    );
    let first = written.find("let held1 = ");
    let second = written.find("let held0 = ");
    assert!(
        first
            .zip(second)
            .is_some_and(|(first, second)| first < second),
        "{written}"
    );
    assert!(written.contains("super::beside(lent0, lent1)"), "{written}");
}

#[test]
fn the_exports_of_a_copied_module_are_named_by_the_nearest_module_of_its_own() {
    let crossing = Crossing::Direct {
        params: vec![DirectParam::Scalar(Scalar::Int(IntType::U32))],
        output: Some(Scalar::Int(IntType::U32)),
    };
    let home = home("super::counted", Safety::Safe);
    let declaring = Declaring::copied("__rydshift_copied_3".to_owned());
    let written = exports_module(
        &[Exported {
            export: "__rydshift_island_7",
            function: island_function("__rydshift_island_7"),
            crossing: &crossing,
            order: &DECLARED,
            home: &home,
            proxies: &NO_PROXIES,
            lent_values: LentValues::Copied,
        }],
        &[],
        &declaring,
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
    let sources: Vec<&str> = relays
        .iter()
        .map(|injection| injection.source.as_str())
        .collect();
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
            lent_values: LentValues::Copied,
        }],
        &[],
        &Declaring::block(),
    );
    assert!(
        written.starts_with("const _: () = { #[unsafe(export_name = \"__rydshift_island_2\")] pub extern \"C\" fn island_2() {"),
        "{written}"
    );
    assert!(written.ends_with("};"), "{written}");
    assert!(
        written.contains("let answer = doubled(held0); "),
        "{written}"
    );
    assert!(!written.contains("super::"), "{written}");
}

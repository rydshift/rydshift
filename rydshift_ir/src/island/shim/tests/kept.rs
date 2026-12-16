//! Values the island keeps: handed on and given back by their handles, and dropped or copied
//! where the host lets go of one or copies it.

use super::super::{Copied, Declaring, Released, exports_module};
use super::{export, home};
use crate::adt::Pointer;
use crate::island::classification::crossing::{
    Access, Borrowed, Crossing, Given, GivenPart, HeldFor, Lend, Taken, TakenPart,
};
use crate::island::classification::handles::{InstanceRecord, Instances};
use crate::island::classification::homes::Safety;
use crate::island::classification::shape::Shape;

#[test]
fn a_value_the_island_keeps_is_handed_on_by_its_handle_and_given_back_as_one() {
    let crossing = Crossing::Bytes {
        params: vec![
            Lend::Handle(Access::Moved),
            Lend::Handle(Access::Shared),
            Lend::Handle(Access::Mutable),
        ],
        output: Given::Option(Box::new(Given::HANDLE)),
    };
    assert_eq!(
        export(
            "__rydshift_island_3",
            &crossing,
            &home("super::merge", Safety::Safe)
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"__rydshift_island_3\")] pub extern \"C\" fn island_3() { crate::__rydshift_support::answered(|input, output| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); let mut input = crate::__rydshift_wire::Input::new(input); let held0: crate::__rydshift_wire::handle::Address = crate::__rydshift_wire::Decode::decode(&mut input)?; let held1: crate::__rydshift_wire::handle::Placed<_> = crate::__rydshift_wire::Decode::decode(&mut input)?; let held2: crate::__rydshift_wire::handle::Placed<_> = crate::__rydshift_wire::Decode::decode(&mut input)?; input.finish()?; let answer = super::merge(unsafe { crate::__rydshift_wire::handle::take(held0) }, unsafe { crate::__rydshift_wire::handle::borrow_placed(held1) }, unsafe { crate::__rydshift_wire::handle::borrow_placed_mut(held2) }); match answer { crate::__rydshift_extern_core::option::Option::None => { crate::__rydshift_wire::Encode::encode(&0_u8, output)?; } crate::__rydshift_extern_core::option::Option::Some(given0) => { crate::__rydshift_wire::Encode::encode(&1_u8, output)?; crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::give(given0), output)?; } } crate::__rydshift_extern_core::result::Result::<(), crate::__rydshift_wire::Fault>::Ok(()) }) } }"
    );
}

#[test]
fn a_slice_of_kept_values_is_lent_and_given_where_its_elements_are() {
    let crossing = Crossing::Bytes {
        params: vec![
            Lend::Elements(Borrowed::Shared),
            Lend::Elements(Borrowed::Mutable),
        ],
        output: Given::Part(GivenPart::ShownElements),
    };
    let written = export(
        "__rydshift_island_4",
        &crossing,
        &home("super::pick", Safety::Safe),
    );
    assert!(
        written.contains("let held0: crate::__rydshift_wire::handle::Elements = ")
            && written.contains("super::pick(unsafe { crate::__rydshift_wire::handle::borrow_elements(held0) }, unsafe { crate::__rydshift_wire::handle::borrow_elements_mut(held1) })")
            && written.contains("crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::show_elements(answer), output)?;"),
        "{written}"
    );
}

#[test]
fn a_copy_of_a_kept_value_is_read_where_the_host_keeps_holding_it() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Handle(Access::Copied)],
        output: Given::ENCODED,
    };
    let written = export(
        "__rydshift_island_5",
        &crossing,
        &home("super::is", Safety::Safe),
    );
    assert!(
        written.contains(
            "super::is(*unsafe { crate::__rydshift_wire::handle::borrow_placed(held0) })"
        ),
        "{written}"
    );
}

#[test]
fn either_side_of_a_result_is_given_as_it_crosses() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Handle(Access::Shared)],
        output: Given::Result(
            Box::new(Given::Part(GivenPart::Shown)),
            Box::new(Given::Option(Box::new(Given::ENCODED))),
        ),
    };
    let written = export(
        "__rydshift_island_8",
        &crossing,
        &home("super::find", Safety::Safe),
    );
    assert!(
        written.contains("match answer { crate::__rydshift_extern_core::result::Result::Ok(given0) => { crate::__rydshift_wire::Encode::encode(&0_u8, output)?; crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::show(given0), output)?; } crate::__rydshift_extern_core::result::Result::Err(given0) => { crate::__rydshift_wire::Encode::encode(&1_u8, output)?; match given0 { crate::__rydshift_extern_core::option::Option::None => { crate::__rydshift_wire::Encode::encode(&0_u8, output)?; } crate::__rydshift_extern_core::option::Option::Some(given1) => { crate::__rydshift_wire::Encode::encode(&1_u8, output)?; crate::__rydshift_wire::Give::give(given1, output)?; } } } } "),
        "{written}"
    );
}

#[test]
fn kept_values_inside_tuples_vectors_boxes_and_arrays_are_each_given() {
    let crossing = Crossing::Bytes {
        params: Vec::new(),
        output: Given::Tuple(vec![
            Given::Vec(Box::new(Given::Tuple(vec![Given::ENCODED, Given::HANDLE]))),
            Given::Box(Box::new(Given::HANDLE)),
            Given::Array(Box::new(Given::HANDLE)),
        ]),
    };
    let written = export(
        "__rydshift_island_9",
        &crossing,
        &home("super::made", Safety::Safe),
    );
    assert!(
        written.contains("{ let (given0_0, given0_1, given0_2,) = answer; crate::__rydshift_wire::parts::give_vec(given0_0, output, |given1, written1| { { let (given2_0, given2_1,) = given1; crate::__rydshift_wire::Give::give(given2_0, written1)?; crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::give(given2_1), written1)?; } crate::__rydshift_extern_core::result::Result::Ok(()) })?; crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::give_boxed(given0_1), output)?; for given1 in given0_2 { crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::give(given1), output)?; } } "),
        "{written}"
    );
}

#[test]
fn kept_values_inside_what_a_function_takes_are_each_moved_out() {
    let moved = || Box::new(Shape::Part(TakenPart::Moved(InstanceRecord::Unrecorded)));
    let crossing = Crossing::Bytes {
        params: vec![
            Lend::Taken(Shape::Vec(Box::new(Shape::Tuple(vec![
                Taken::ENCODED,
                Shape::Part(TakenPart::Moved(InstanceRecord::Unrecorded)),
            ])))),
            Lend::Taken(Shape::Box(moved())),
            Lend::Taken(Shape::Option(Box::new(Shape::Part(TakenPart::Copied(
                InstanceRecord::Unrecorded,
            ))))),
        ],
        output: Given::ENCODED,
    };
    let written = export(
        "__rydshift_island_9",
        &crossing,
        &home("super::taken", Safety::Safe),
    );
    for expected in [
        "let held0 = crate::__rydshift_wire::parts::take_vec(&mut input, |input0| crate::__rydshift_extern_core::result::Result::Ok((crate::__rydshift_wire::Decode::decode(input0)?,unsafe { crate::__rydshift_wire::handle::take(crate::__rydshift_wire::Decode::decode(input0)?) },)))?; ",
        "let held1 = unsafe { crate::__rydshift_wire::handle::take_boxed(crate::__rydshift_wire::Decode::decode(&mut input)?) }; ",
        "let held2 = crate::__rydshift_wire::parts::take_option(&mut input, |input0| crate::__rydshift_extern_core::result::Result::Ok(*unsafe { crate::__rydshift_wire::handle::borrow_placed(crate::__rydshift_wire::Decode::decode(input0)?) }))?; ",
        "super::taken(held0, held1, held2)",
    ] {
        assert!(written.contains(expected), "{expected}\n{written}");
    }
}

#[test]
fn kept_values_inside_what_a_function_changes_are_given_back_however_the_call_ends() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::ChangedParts(Shape::hash_map(
            Shape::Part(TakenPart::Encoded),
            Shape::Part(TakenPart::Encoded),
            Shape::Part(TakenPart::Moved(InstanceRecord::Unrecorded)),
        ))],
        output: Given::ENCODED,
    };
    let written = export(
        "__rydshift_island_9",
        &crossing,
        &home("super::changed", Safety::Safe),
    );
    for expected in [
        "let mut held0 = crate::__rydshift_wire::hashed::take_hash_map(&mut input, |input0| crate::__rydshift_extern_core::result::Result::Ok(crate::__rydshift_wire::Decode::decode(input0)?), |input0| crate::__rydshift_extern_core::result::Result::Ok(crate::__rydshift_wire::Decode::decode(input0)?), |input0| ",
        "super::changed(&mut held0)",
        "})); crate::__rydshift_wire::hashed::give_hash_map(held0, output, |given0, written0| { crate::__rydshift_wire::Give::give(given0, written0)?; crate::__rydshift_extern_core::result::Result::Ok(()) }, |given0, written0| { crate::__rydshift_wire::Give::give(given0, written0)?; crate::__rydshift_extern_core::result::Result::Ok(()) }, |given0, written0| ",
    ] {
        assert!(written.contains(expected), "{expected}\n{written}");
    }
}

#[test]
fn a_kept_value_that_may_store_a_parameter_keeps_what_the_call_does() {
    let crossing = Crossing::Bytes {
        params: vec![
            Lend::Storing(Borrowed::Mutable),
            Lend::Storing(Borrowed::Shared),
            Lend::Lent {
                changed: false,
                held: HeldFor::Values,
            },
        ],
        output: Given::ENCODED,
    };
    let written = export(
        "__rydshift_island_9",
        &crossing,
        &home("super::stored", Safety::Safe),
    );
    assert!(
        written.contains("super::stored(unsafe { crate::__rydshift_wire::handle::borrow_storing_mut(held0) }, unsafe { crate::__rydshift_wire::handle::borrow_storing(held1) }, lent2)"),
        "{written}"
    );
}

#[test]
fn what_values_given_borrow_to_change_goes_home_once_they_are_gone() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Lent {
            changed: true,
            held: HeldFor::Values,
        }],
        output: Given::ENCODED,
    };
    assert_eq!(crossing.goes_home(), [0]);
    let written = export(
        "__rydshift_island_9",
        &crossing,
        &home("super::filled", Safety::Safe),
    );
    assert!(
        written.contains("let held0 = unsafe { crate::__rydshift_wire::kept::keep_going_home(crate::__rydshift_wire::Decode::decode(&mut input)?, crate::__rydshift_wire::lend::Held::answered()) }; "),
        "{written}"
    );
    assert!(!written.contains("give_back"), "{written}");
}

#[test]
fn a_value_the_host_lets_go_of_is_dropped_in_the_island() {
    assert_eq!(
        exports_module(
            &[],
            &[Released {
                export: "rydshift:lib:buffers:drop:2",
                function: "drop_2".to_owned(),
                name: "Buffer",
                lifetimes: 0,
                copied: None,
                pointer: Pointer::Thin,
                instances: Instances::Alike,
            }],
            &Declaring::named()
        ),
        "mod __rydshift_exports { use super::*; #[unsafe(export_name = \"rydshift:lib:buffers:drop:2\")] pub extern \"C\" fn drop_2(address: usize) { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::handle::release_placed::<super::Buffer>(crate::__rydshift_wire::handle::Placed::at(crate::__rydshift_wire::handle::Address(address))) }) } }"
    );
}

#[test]
fn a_value_that_borrows_is_dropped_with_its_lifetimes_elided() {
    let written = exports_module(
        &[],
        &[Released {
            export: "rydshift:lib:readers:drop:3",
            function: "drop_3".to_owned(),
            name: "Reader",
            lifetimes: 2,
            copied: None,
            pointer: Pointer::Thin,
            instances: Instances::Alike,
        }],
        &Declaring::named(),
    );
    assert!(
        written.contains("release_placed::<super::Reader<'_, '_>>("),
        "{written}"
    );
}

#[test]
fn a_value_only_a_pointer_knows_the_size_of_is_dropped_by_its_address_and_metadata() {
    let written = exports_module(
        &[],
        &[Released {
            export: "rydshift:lib:spelled:drop:5",
            function: "drop_5".to_owned(),
            name: "Spelled",
            lifetimes: 0,
            copied: None,
            pointer: Pointer::Wide,
            instances: Instances::Alike,
        }],
        &Declaring::named(),
    );
    assert!(
        written.contains("fn drop_5(address: usize, extent: usize) { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::handle::release_placed::<super::Spelled>(crate::__rydshift_wire::handle::Placed::of_words(address, extent)) }) }"),
        "{written}"
    );
}

#[test]
fn a_value_of_a_copy_type_is_copied_into_a_box_of_its_own() {
    let written = exports_module(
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
            pointer: Pointer::Thin,
            instances: Instances::Alike,
        }],
        &Declaring::named(),
    );
    assert!(
        written.contains("#[unsafe(export_name = \"rydshift:lib:starts:copy:4\")] pub extern \"C\" fn copy_4(address: usize) -> usize { crate::__rydshift_support::guarded(|| { let _kept = crate::__rydshift_wire::kept::Frame::enter(); unsafe { crate::__rydshift_wire::handle::give(*crate::__rydshift_wire::handle::borrow::<super::Start>(crate::__rydshift_wire::handle::Address(address))) }.0 }) }"),
        "{written}"
    );
}

#[test]
fn a_value_of_a_type_whose_instances_differ_is_dropped_and_copied_as_its_record_says() {
    let written = exports_module(
        &[],
        &[Released {
            export: "rydshift:lib:slots:drop:6",
            function: "drop_6".to_owned(),
            name: "Slot",
            lifetimes: 0,
            copied: Some(Copied {
                export: "rydshift:lib:slots:copy:6",
                function: "copy_6".to_owned(),
            }),
            pointer: Pointer::Thin,
            instances: Instances::Each,
        }],
        &Declaring::named(),
    );
    for expected in [
        "fn drop_6(address: usize) { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::handle::release_instanced(address, 0) }) }",
        "unsafe { crate::__rydshift_wire::handle::copy_instanced(crate::__rydshift_wire::handle::Address(address)) }.0",
    ] {
        assert!(written.contains(expected), "{expected}\n{written}");
    }
    let wide = exports_module(
        &[],
        &[Released {
            export: "rydshift:lib:tails:drop:7",
            function: "drop_7".to_owned(),
            name: "Tail",
            lifetimes: 0,
            copied: None,
            pointer: Pointer::Wide,
            instances: Instances::Each,
        }],
        &Declaring::named(),
    );
    assert!(
        wide.contains("fn drop_7(address: usize, extent: usize) { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::handle::release_instanced(address, extent) }) }"),
        "{wide}"
    );
}

#[test]
fn a_value_of_a_type_whose_instances_differ_records_its_instance_in_its_crates_wire() {
    let given = |record: InstanceRecord| {
        export(
            "__rydshift_island_10",
            &Crossing::Bytes {
                params: Vec::new(),
                output: Shape::Tuple(vec![
                    Shape::Part(GivenPart::Handle(record.clone())),
                    Shape::Box(Box::new(Shape::Part(GivenPart::Handle(record)))),
                ]),
            },
            &home("super::made", Safety::Safe),
        )
    };
    let own = given(InstanceRecord::Wire(None));
    for expected in [
        "crate::__rydshift_wire::handle::give_instanced(",
        "crate::__rydshift_wire::handle::give_boxed_instanced(",
    ] {
        assert!(own.contains(expected), "{expected}\n{own}");
    }
    let linked = given(InstanceRecord::Wire(Some("slots".to_owned())));
    for expected in [
        "crate::__rydshift_extern_slots::__rydshift_wire::handle::give_instanced(",
        "crate::__rydshift_extern_slots::__rydshift_wire::handle::give_boxed_instanced(",
    ] {
        assert!(linked.contains(expected), "{expected}\n{linked}");
    }
}

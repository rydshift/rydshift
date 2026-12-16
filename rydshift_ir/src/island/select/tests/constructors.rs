//! The constructors in the island of a type whose values stay there, which translated code
//! that cannot run in the island builds such a value with.

use std::collections::{BTreeMap, BTreeSet};

use super::{analysed, declared, enabled, ids, item, place, site, span_id, symbol_id, symbols};
use crate::adt::Pointer;
use crate::island::classification::crossing::{Crossing, Given, Lend};
use crate::island::classification::handles::{HandleHosting, HandleType, InstanceRecord};
use crate::island::classification::refusals::CannotCross;
use crate::island::classification::{Candidate, Classification, Owner, Reach};
use crate::island::manifest::Position;
use crate::island::select::select;
use crate::need::Need;

/// A type `item2` that holds a raw pointer, which `item4` reads the fields of, and whose
/// constructor `item6` the generic `item5` builds a value with. `item7` builds one too, and is
/// set aside for a need of its own.
fn failures(kept: bool) -> Classification {
    let constructor = Candidate {
        handles: BTreeSet::from([symbol_id(2)]),
        ..declared(
            Crossing::Bytes {
                params: vec![Lend::Owned],
                output: Given::HANDLE,
            },
            "failures.rs",
            Position::End,
        )
    };
    let mut needs = vec![item(7, 1, vec![site(Need::Transmute, 70)])];
    if kept {
        needs.push(item(2, 1, vec![site(Need::RawPointer, 3)]));
    }
    Classification {
        needs,
        candidates: BTreeMap::from([
            (symbol_id(5), Err(CannotCross::Generic)),
            (symbol_id(6), Ok(constructor)),
        ]),
        reach: BTreeMap::from([
            (symbol_id(2), Reach::Everywhere),
            (symbol_id(4), Reach::Named(BTreeSet::new())),
            (symbol_id(5), Reach::Everywhere),
            (
                symbol_id(6),
                Reach::Named(BTreeSet::from([
                    Owner::Item(symbol_id(5)),
                    Owner::Item(symbol_id(7)),
                ])),
            ),
            (symbol_id(7), Reach::Named(BTreeSet::new())),
        ]),
        handles: BTreeMap::from([(
            symbol_id(2),
            Ok(HandleType {
                name: "Failure".to_owned(),
                hosting: HandleHosting::Local {
                    relay: Default::default(),
                    place: place("failures.rs", Position::Brace(80)),
                    lifetimes: 0,
                },
                exposed: true,
                copied: false,
                pointer: Pointer::Thin,
                instances: InstanceRecord::Unrecorded,
            }),
        )]),
        representations: BTreeMap::from([(
            symbol_id(2),
            BTreeMap::from([(Owner::Item(symbol_id(4)), span_id(40))]),
        )]),
        constructors: BTreeMap::from([(symbol_id(6), symbol_id(2))]),
        session: analysed(),
        ..Classification::default()
    }
}

#[test]
fn generic_code_builds_a_kept_value_through_the_island_s_constructor() {
    let selection = select(&failures(true), &enabled(), &symbols());
    // What builds a value is translated, and only what reads its fields is set aside.
    assert!(!selection.set_aside.contains(&symbol_id(5)));
    assert!(selection.set_aside.is_superset(&ids(&[2, 4, 6, 7])));
    assert!(selection.islands.contains_key(&symbol_id(6)));
    assert!(
        selection.rejections.is_empty(),
        "{:?}",
        selection.rejections
    );
}

#[test]
fn a_type_that_keeps_no_values_in_the_island_has_no_constructor_there() {
    let selection = select(&failures(false), &enabled(), &symbols());
    assert!(!selection.set_aside.contains(&symbol_id(6)));
    assert!(!selection.islands.contains_key(&symbol_id(6)));
}

#[test]
fn a_constructor_only_island_code_reaches_needs_no_export() {
    let mut classification = failures(true);
    classification.reach.insert(
        symbol_id(6),
        Reach::Named(BTreeSet::from([Owner::Item(symbol_id(7))])),
    );
    let selection = select(&classification, &enabled(), &symbols());
    assert!(!selection.islands.contains_key(&symbol_id(6)));
}

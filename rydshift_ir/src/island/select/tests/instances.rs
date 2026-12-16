//! A generic island function no host proxy can stand in for, reached at each instance translated
//! code makes of it.

use std::collections::{BTreeMap, BTreeSet};

use super::super::{Through, select};
use super::{analysed, declared, enabled, nested, refused, symbol_id, symbols, takes};
use crate::island::classification::refusals::{CannotCross, Unproxied};
use crate::island::classification::{Audience, Classification, Instantiated, Owner, Reach};
use crate::island::home::Scalar;
use crate::island::manifest::Position;
use crate::types::IntType;

/// An instance at `arguments` that item `maker` makes, which crosses as `candidate` says.
fn instance(arguments: &str, maker: usize, crosses: bool) -> Instantiated {
    Instantiated {
        arguments: arguments.to_owned(),
        candidate: if crosses {
            Ok(declared(
                takes(Scalar::Int(IntType::I32)),
                "a.rs",
                Position::End,
            ))
        } else {
            Err(CannotCross::Unnamed {
                name: "{closure}".to_owned(),
            })
        },
        makers: BTreeSet::from([symbol_id(maker)]),
        made_elsewhere: false,
    }
}

/// Item 9 of `nested`, generic over a constant and needing the island, at `instances`, named by
/// items 5 and 6, which need nothing.
fn generic(instances: Vec<Instantiated>) -> Classification {
    let mut crate_facts = nested();
    crate_facts
        .needs
        .retain(|needy| needy.owner == Owner::Item(symbol_id(9)));
    crate_facts.session = analysed();
    let crossing = || {
        Ok(declared(
            takes(Scalar::Int(IntType::I32)),
            "a.rs",
            Position::End,
        ))
    };
    crate_facts.candidates = BTreeMap::from([
        (symbol_id(9), Err(CannotCross::Generic)),
        (symbol_id(5), crossing()),
        (symbol_id(6), crossing()),
    ]);
    crate_facts.proxied = BTreeMap::from([(
        symbol_id(9),
        Err(CannotCross::Unproxied {
            parameter: "N".to_owned(),
            why: Box::new(Unproxied::Const),
        }),
    )]);
    crate_facts.instances = BTreeMap::from([(symbol_id(9), instances)]);
    let callers = BTreeSet::from([Owner::Item(symbol_id(5)), Owner::Item(symbol_id(6))]);
    crate_facts.reach = BTreeMap::from([
        (symbol_id(9), Reach::Named(callers)),
        (symbol_id(5), Reach::Everywhere),
        (symbol_id(6), Reach::Everywhere),
    ]);
    crate_facts
}

/// The places of the instances item 9 has an export of.
fn exported(crate_facts: &Classification) -> Option<Vec<usize>> {
    let selection = select(crate_facts, &enabled(), &symbols());
    assert_eq!(selection.rejections, Vec::new());
    match &selection.islands.get(&symbol_id(9))?.through {
        Through::Instances(instances) => {
            Some(instances.iter().map(|instance| instance.place).collect())
        }
        Through::Whole { .. } => None,
    }
}

#[test]
fn each_instance_translated_code_makes_has_an_export() {
    let crate_facts = generic(vec![instance("2", 5, true), instance("3", 6, true)]);
    assert_eq!(exported(&crate_facts), Some(vec![0, 1]));
}

#[test]
fn an_instance_only_the_island_makes_has_none() {
    let mut crate_facts = generic(vec![
        instance("2", 5, true),
        instance("{closure}", 6, false),
    ]);
    // Item 6 runs in the island, and makes its instance there.
    crate_facts.forced = BTreeSet::from([symbol_id(6)]);
    assert_eq!(exported(&crate_facts), Some(vec![0]));
}

#[test]
fn what_makes_an_instance_that_cannot_cross_is_the_export_in_its_place() {
    let crate_facts = generic(vec![
        instance("2", 5, true),
        instance("{closure}", 6, false),
    ]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(selection.rejections, Vec::new());
    assert!(selection.islands.contains_key(&symbol_id(5)));
    assert!(selection.islands.contains_key(&symbol_id(6)));
    assert!(!selection.islands.contains_key(&symbol_id(9)));
}

#[test]
fn a_generic_caller_other_crates_instantiate_is_set_aside_with_it() {
    let mut crate_facts = generic(vec![instance("2", 5, true)]);
    crate_facts
        .candidates
        .insert(symbol_id(6), Err(CannotCross::Generic));
    crate_facts
        .reach
        .insert(symbol_id(6), Reach::Public(BTreeSet::new()));
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(selection.rejections, Vec::new());
    assert!(selection.set_aside.contains(&symbol_id(6)));
    assert!(selection.instantiated.contains(&symbol_id(6)));
    // A package's program may call it at constants the crate makes no instance of what it calls
    // at, which no island has: it is refused, as what it calls would be.
    crate_facts.session.audience = Audience::Program;
    let package = select(&crate_facts, &enabled(), &symbols());
    assert!(!package.instantiated.contains(&symbol_id(6)));
    assert_eq!(
        package
            .rejections
            .iter()
            .map(|rejection| rejection.owner)
            .collect::<Vec<_>>(),
        vec![Owner::Item(symbol_id(6))]
    );
}

#[test]
fn a_package_function_no_code_of_the_crate_makes_an_instance_of_is_refused() {
    let mut crate_facts = generic(Vec::new());
    crate_facts.session.audience = Audience::Program;
    crate_facts
        .reach
        .insert(symbol_id(9), Reach::Public(BTreeSet::new()));
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(
        selection.rejections,
        vec![refused(
            Owner::Item(symbol_id(9)),
            31,
            "rydshift: raw pointers need an island, and `item9` cannot be one: it is generic, and its type parameter `N` is a const parameter"
        )]
    );
}

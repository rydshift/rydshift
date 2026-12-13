//! Generic code only an island runs that is public, which the crates that name it instantiate in
//! their own islands, and what names such code of a linked crate.

use std::collections::{BTreeMap, BTreeSet};

use super::super::select;
use super::{
    analysed, declared, enabled, module_id, nested, opt_in, refused, span_id, symbol_id, symbols,
    takes,
};
use crate::island::classification::refusals::CannotCross;
use crate::island::classification::{Audience, Classification, Owner, Reach};
use crate::island::home::Scalar;
use crate::island::manifest::Position;
use crate::symbol::SymbolId;
use crate::types::IntType;

/// Item 9 of `nested`, generic and needing the island, reached as `reach`, and item 5 a function
/// that crosses.
fn generic(reach: Reach) -> Classification {
    let mut crate_facts = nested();
    crate_facts
        .needs
        .retain(|needy| needy.owner == Owner::Item(symbol_id(9)));
    crate_facts.session = analysed();
    crate_facts.candidates = BTreeMap::from([
        (symbol_id(9), Err(CannotCross::Generic)),
        (
            symbol_id(5),
            Ok(declared(
                takes(Scalar::Int(IntType::I32)),
                "a.rs",
                Position::End,
            )),
        ),
    ]);
    crate_facts.reach = BTreeMap::from([(symbol_id(9), reach)]);
    crate_facts
}

#[test]
fn public_generic_code_is_instantiated_by_the_crates_that_name_it() {
    // Named by item 5 in the crate, which exports it at its own types, and by other crates.
    let named = BTreeSet::from([Owner::Item(symbol_id(5))]);
    let selection = select(&generic(Reach::Public(named)), &enabled(), &symbols());
    assert_eq!(selection.rejections, Vec::new());
    assert!(selection.islands.contains_key(&symbol_id(5)));
    assert_eq!(
        selection
            .instantiated
            .into_iter()
            .collect::<Vec<SymbolId>>(),
        vec![symbol_id(9)]
    );
    // Named by nothing in the crate, only other crates reach it.
    let unnamed = select(
        &generic(Reach::Public(BTreeSet::new())),
        &enabled(),
        &symbols(),
    );
    assert_eq!(unnamed.rejections, Vec::new());
    assert!(unnamed.instantiated.contains(&symbol_id(9)));
}

#[test]
fn public_generic_code_of_the_package_is_refused() {
    // The program's own code names it, and instantiates nothing.
    let mut package = generic(Reach::Public(BTreeSet::new()));
    package.session.audience = Audience::Program;
    let selection = select(&package, &enabled(), &symbols());
    assert!(selection.instantiated.is_empty());
    assert_eq!(
        selection.rejections,
        vec![refused(
            Owner::Item(symbol_id(9)),
            31,
            "rydshift: raw pointers need an island, and `item9` cannot be one: it is generic"
        )]
    );
}

#[test]
fn public_generic_code_a_module_names_is_refused() {
    let by_a_module = BTreeSet::from([Owner::Module(module_id(1))]);
    let selection = select(&generic(Reach::Public(by_a_module)), &enabled(), &symbols());
    assert!(selection.instantiated.is_empty());
    assert_eq!(
        selection.rejections,
        vec![refused(
            Owner::Item(symbol_id(9)),
            31,
            "rydshift: raw pointers need an island, and `item9` cannot be one: it is generic"
        )]
    );
}

#[test]
fn what_names_linked_code_only_an_island_runs_is_set_aside_with_it() {
    // Item 5 names item 6, a linked crate's generic function only an island runs.
    let mut crate_facts = generic(Reach::Named(BTreeSet::new()));
    crate_facts.island_callers =
        BTreeMap::from([(Owner::Item(symbol_id(5)), (symbol_id(6), span_id(40)))]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(selection.rejections, Vec::new());
    assert!(selection.set_aside.contains(&symbol_id(5)));
    assert!(selection.islands.contains_key(&symbol_id(5)));
    // A build without islands has nowhere to instantiate it.
    let without = select(&crate_facts, &opt_in(&[]), &symbols());
    assert!(without.rejections.iter().any(|rejection| {
        rejection.owner == Owner::Item(symbol_id(5))
            && rejection.span == span_id(40)
            && rejection.message
                == "rydshift: `item6` only an island runs, and this build has no islands"
            && rejection.help.as_deref() == Some("opt in")
    }));
}

#[test]
fn the_programs_half_of_an_island_value_is_never_set_aside_for_what_it_names() {
    let mut crate_facts = generic(Reach::Named(BTreeSet::new()));
    crate_facts.island_callers =
        BTreeMap::from([(Owner::Item(symbol_id(5)), (symbol_id(6), span_id(40)))]);
    crate_facts.anchored = BTreeSet::from([symbol_id(5)]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert!(!selection.set_aside.contains(&symbol_id(5)));
    assert!(!selection.islands.contains_key(&symbol_id(5)));
}

#[test]
fn a_declaration_of_no_item_that_names_linked_code_only_an_island_runs_goes_with_the_island() {
    let mut crate_facts = generic(Reach::Named(BTreeSet::new()));
    crate_facts.island_callers =
        BTreeMap::from([(Owner::Module(module_id(1)), (symbol_id(6), span_id(41)))]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(selection.rejections, Vec::new());
}

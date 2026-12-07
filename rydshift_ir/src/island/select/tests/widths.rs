//! Selection where a pointer-sized value is not the same value in the island.

use std::collections::BTreeSet;

use super::islands::helper;
use super::{declared, enabled, select, symbol_id, symbols, takes};
use crate::island::classification::{Candidate, Owner, Reach};
use crate::island::home::Scalar;
use crate::island::manifest::Position;
use crate::types::IntType;

#[test]
fn the_callers_of_what_takes_a_value_as_wide_as_a_pointer_stand_in_for_it_where_widths_differ() {
    // Item 9 takes a `usize`, 64 bits where the crate is analysed and 32 in the island; items 3
    // and 5 alone call it.
    let named = BTreeSet::from([Owner::Item(symbol_id(3)), Owner::Item(symbol_id(5))]);
    let mut crate_facts = helper(Reach::Named(named));
    crate_facts.candidates.insert(
        symbol_id(9),
        Ok(Candidate {
            pointer_sized: Some("usize".to_owned()),
            ..declared(takes(Scalar::Int(IntType::Usize)), "a.rs", Position::End)
        }),
    );
    crate_facts.candidates.insert(
        symbol_id(5),
        Ok(declared(
            takes(Scalar::Int(IntType::I32)),
            "a.rs",
            Position::End,
        )),
    );
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(selection.rejections, Vec::new());
    assert!(selection.set_aside.contains(&symbol_id(5)));
    assert!(selection.islands.contains_key(&symbol_id(5)));
    assert!(!selection.islands.contains_key(&symbol_id(9)));
}

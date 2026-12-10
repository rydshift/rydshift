//! Statics that hold state, and what goes to the island with one.

use std::collections::{BTreeMap, BTreeSet};

use super::{ids, symbol_id};
use crate::island::classification::{Classification, Owner};
use crate::island::select::shared::share_state;

/// A static `item3` that holds state, named by `item4`, the method of an impl of a trait for the
/// type `item2`.
fn held_by_a_method() -> Classification {
    Classification {
        stateful: BTreeMap::from([(symbol_id(3), BTreeSet::from([Owner::Item(symbol_id(4))]))]),
        trait_impls: BTreeMap::from([(symbol_id(2), BTreeSet::from([symbol_id(4)]))]),
        ..Classification::default()
    }
}

#[test]
fn a_method_that_names_a_static_the_island_holds_takes_its_type_there() {
    let mut set_aside = ids(&[3]);
    share_state(&held_by_a_method(), &mut set_aside);
    assert_eq!(set_aside, ids(&[2, 3, 4]));
}

#[test]
fn a_method_set_aside_before_its_static_still_takes_its_type_there() {
    let mut set_aside = ids(&[3, 4]);
    share_state(&held_by_a_method(), &mut set_aside);
    assert_eq!(set_aside, ids(&[2, 3, 4]));
}

#[test]
fn a_static_the_island_does_not_hold_takes_nothing_there() {
    let mut set_aside = ids(&[5]);
    share_state(&held_by_a_method(), &mut set_aside);
    assert_eq!(set_aside, ids(&[5]));
}

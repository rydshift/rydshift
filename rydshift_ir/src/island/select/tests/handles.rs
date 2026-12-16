//! Selection of the types whose values stay in an island, and of what reaches their
//! representation.

use std::collections::{BTreeMap, BTreeSet};

use super::{analysed, declared, enabled, ids, item, place, site, span_id, symbol_id, symbols};
use crate::adt::{Opaque, Pointer};
use crate::island::classification::crossing::{Access, Crossing, Given, Lend};
use crate::island::classification::handles::{
    HandleHosting, HandleType, InstanceRecord, Instances,
};
use crate::island::classification::refusals::{CannotCross, Uncrossed, Why};
use crate::island::classification::{Candidate, Classification, Owner, Reach};
use crate::island::manifest::Position;
use crate::island::select::select;
use crate::need::Need;
use crate::symbol::{CrateKey, SymbolId};

/// A crate with a type `item2` that holds a raw pointer, which `item4` reads the fields of
/// and `item5` builds: `item4` is lent a value of it, and `item5` gives one.
fn buffers() -> Classification {
    let lent = Candidate {
        handles: BTreeSet::from([symbol_id(2)]),
        ..declared(
            Crossing::Bytes {
                params: vec![Lend::Handle(Access::Shared)],
                output: Given::ENCODED,
            },
            "lib.rs",
            Position::End,
        )
    };
    let given = Candidate {
        handles: BTreeSet::from([symbol_id(2)]),
        ..declared(
            Crossing::Bytes {
                params: Vec::new(),
                output: Given::HANDLE,
            },
            "lib.rs",
            Position::End,
        )
    };
    Classification {
        needs: vec![item(2, 1, vec![site(Need::RawPointer, 3)])],
        candidates: BTreeMap::from([(symbol_id(4), Ok(lent)), (symbol_id(5), Ok(given))]),
        reach: BTreeMap::from([
            (symbol_id(2), Reach::Everywhere),
            (symbol_id(4), Reach::Everywhere),
            (symbol_id(5), Reach::Everywhere),
        ]),
        handles: BTreeMap::from([(
            symbol_id(2),
            Ok(HandleType {
                name: "Buffer".to_owned(),
                hosting: HandleHosting::Local {
                    relay: Default::default(),
                    place: place("buffers.rs", Position::Brace(80)),
                    lifetimes: 0,
                },
                exposed: false,
                copied: false,
                pointer: Pointer::Thin,
                instances: InstanceRecord::Unrecorded,
            }),
        )]),
        representations: BTreeMap::from([(
            symbol_id(2),
            BTreeMap::from([
                (Owner::Item(symbol_id(4)), span_id(40)),
                (Owner::Item(symbol_id(5)), span_id(50)),
            ]),
        )]),
        session: analysed(),
        ..Classification::default()
    }
}

#[test]
fn what_reaches_the_representation_of_a_kept_type_is_set_aside_with_it() {
    let selection = select(&buffers(), &enabled(), &symbols());
    assert_eq!(selection.set_aside, ids(&[2, 4, 5]));
    assert_eq!(
        selection.islands.keys().copied().collect::<BTreeSet<_>>(),
        ids(&[4, 5])
    );
    // The type is no function, and nothing about it is wrong.
    assert!(
        selection.rejections.is_empty(),
        "{:?}",
        selection.rejections
    );
    assert_eq!(
        selection.opaque,
        BTreeMap::from([(
            symbol_id(2),
            Opaque {
                drop: Some("rydshift:lib:fixture:drop:2".to_owned()),
                copy: None,
                pointer: Pointer::Thin,
                instances: Instances::Alike,
            }
        )])
    );
}

#[test]
fn the_island_drops_a_kept_value_from_the_module_of_its_type() {
    let selection = select(&buffers(), &enabled(), &symbols());
    let build = selection.build.as_ref();
    assert!(
        build.is_some_and(|build| build
            .exports
            .contains(&"rydshift:lib:fixture:drop:2".to_owned())),
        "{build:?}"
    );
    let written = build
        .into_iter()
        .flat_map(|build| &build.injections)
        .find(|injection| injection.file.ends_with("buffers.rs"))
        .map(|injection| injection.source.as_str());
    assert!(
        written.is_some_and(|source| source.contains(
            "pub extern \"C\" fn drop_2(address: usize) { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::handle::release_placed::<super::Buffer>(crate::__rydshift_wire::handle::Placed::at(crate::__rydshift_wire::handle::Address(address)))"
        )),
        "{written:?}"
    );
}

#[test]
fn a_dependency_handle_reuses_its_dependency_release_export() {
    let dependency = SymbolId {
        krate: CrateKey(1),
        index: 2,
    };
    let release = "rydshift:lib:dependency:drop:2".to_owned();
    let candidate = Candidate {
        handles: BTreeSet::from([dependency]),
        ..declared(
            Crossing::Bytes {
                params: vec![Lend::Handle(Access::Moved)],
                output: Given::HANDLE,
            },
            "lib.rs",
            Position::End,
        )
    };
    let mut crate_facts = Classification {
        needs: vec![item(4, 1, vec![site(Need::RawPointer, 3)])],
        candidates: BTreeMap::from([(symbol_id(4), Ok(candidate))]),
        reach: BTreeMap::from([(symbol_id(4), Reach::Everywhere)]),
        handles: BTreeMap::from([(
            dependency,
            Ok(HandleType {
                name: "DependencyValue".to_owned(),
                hosting: HandleHosting::Dependency {
                    release: Some(release.clone()),
                    copy: None,
                },
                exposed: true,
                copied: false,
                pointer: Pointer::Thin,
                instances: InstanceRecord::Unrecorded,
            }),
        )]),
        session: analysed(),
        ..Classification::default()
    };
    crate_facts
        .mentions
        .insert(dependency, BTreeSet::from([Owner::Item(symbol_id(4))]));
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(
        selection.opaque,
        BTreeMap::from([(
            dependency,
            Opaque {
                drop: Some(release),
                copy: None,
                pointer: Pointer::Thin,
                instances: Instances::Alike,
            }
        )])
    );
    assert_eq!(
        selection.build.map(|build| build.exports),
        Some(vec!["rydshift:lib:fixture:island:4".to_owned()])
    );
    assert!(selection.rejections.is_empty());
}

#[test]
fn a_kept_type_no_island_gives_a_value_of_has_nothing_to_drop() {
    let mut crate_facts = buffers();
    crate_facts.candidates.remove(&symbol_id(5));
    crate_facts.representations = BTreeMap::from([(symbol_id(2), BTreeMap::new())]);
    crate_facts
        .reach
        .insert(symbol_id(4), Reach::Named(BTreeSet::new()));
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(
        selection.opaque,
        BTreeMap::from([(
            symbol_id(2),
            Opaque {
                drop: None,
                copy: None,
                pointer: Pointer::Thin,
                instances: Instances::Alike,
            }
        )])
    );
    assert_eq!(selection.build, None);
}

#[test]
fn without_islands_nothing_is_kept_and_the_need_is_the_error() {
    let selection = select(&buffers(), &super::opt_in(&[]), &symbols());
    assert_eq!(selection.opaque, BTreeMap::new());
    assert_eq!(selection.set_aside, ids(&[2]));
    assert_eq!(selection.rejections.len(), 1);
}

#[test]
fn a_translated_type_a_function_takes_by_handle_is_seeded_and_then_kept() {
    let mut crate_facts = buffers();
    // The type's own need is one the back end expresses, so it is translated; the function
    // that would take it by handle is set aside for another. A raw pointer would not do: a type
    // that holds one stays in the island once set-aside code reaches it.
    crate_facts.needs = vec![
        item(2, 1, vec![site(Need::Threads, 3)]),
        item(4, 1, vec![site(Need::Transmute, 6)]),
    ];
    let mut capabilities = enabled();
    capabilities.expresses.insert(Need::Threads);
    let selection = select(&crate_facts, &capabilities, &symbols());
    assert_eq!(selection.opaque, BTreeMap::new());
    assert_eq!(
        selection
            .rejections
            .iter()
            .map(|rejection| rejection.message.as_str())
            .collect::<Vec<_>>(),
        [format!(
            "rydshift: `transmute` calls need an island, and `item4` cannot be one: {}",
            CannotCross::Translated {
                name: "Buffer".to_owned(),
                ty: symbol_id(2),
            }
        )]
    );
    assert_eq!(selection.seeds, ids(&[2]));
    // Seeded, every value of the type stays in the island, and the function takes it there.
    crate_facts.seeded = ids(&[2]);
    let selection = select(&crate_facts, &capabilities, &symbols());
    assert!(selection.seeds.is_empty());
    assert!(selection.set_aside.contains(&symbol_id(2)));
    assert!(selection.opaque.contains_key(&symbol_id(2)));
    assert!(selection.islands.contains_key(&symbol_id(4)));
    assert!(selection.rejections.is_empty());
}

/// `buffers`, where `item7` is the method of a trait's impl for the type, which has a need of
/// its own and cannot be an island function, and `item8` is translated and has a value of the
/// type when `seen`.
fn with_a_trait_method(seen: bool) -> Classification {
    let mut crate_facts = buffers();
    crate_facts
        .needs
        .push(item(7, 1, vec![site(Need::RawPointer, 70)]));
    crate_facts
        .candidates
        .insert(symbol_id(7), Err(CannotCross::ImplFromMacro));
    crate_facts.reach.insert(symbol_id(7), Reach::Everywhere);
    crate_facts.trait_impls = BTreeMap::from([(symbol_id(2), BTreeSet::from([symbol_id(7)]))]);
    // `item4` and `item5` are not reached by anything translated, so only `item8` can show
    // translated code a value of the type.
    crate_facts.candidates.remove(&symbol_id(5));
    crate_facts
        .reach
        .insert(symbol_id(4), Reach::Named(BTreeSet::new()));
    crate_facts
        .reach
        .insert(symbol_id(5), Reach::Named(BTreeSet::new()));
    if seen {
        crate_facts.mentions =
            BTreeMap::from([(symbol_id(2), BTreeSet::from([Owner::Item(symbol_id(8))]))]);
    }
    crate_facts
}

#[test]
fn the_trait_methods_of_a_kept_type_translated_code_never_sees_are_the_island_s() {
    let selection = select(&with_a_trait_method(false), &enabled(), &symbols());
    assert!(
        selection.rejections.is_empty(),
        "{:?}",
        selection.rejections
    );
    assert!(selection.set_aside.contains(&symbol_id(7)));
    assert!(!selection.islands.contains_key(&symbol_id(7)));
}

#[test]
fn the_trait_methods_of_a_kept_type_translated_code_sees_must_cross() {
    let selection = select(&with_a_trait_method(true), &enabled(), &symbols());
    assert_eq!(
        selection
            .rejections
            .iter()
            .map(|rejection| (rejection.span, rejection.message.as_str()))
            .collect::<Vec<_>>(),
        [(
            span_id(70),
            "rydshift: raw pointers need an island, and `item7` cannot be one: its impl is written by a macro"
        )]
    );
}

#[test]
fn what_reaches_into_a_kept_value_and_cannot_be_an_island_is_reported_where_it_does() {
    let mut crate_facts = buffers();
    let held = Uncrossed {
        ty: "Buffer".to_owned(),
        within: Some("Vec<Buffer>".to_owned()),
        why: Some(Why::Held),
        seed: None,
    };
    crate_facts.candidates.insert(
        symbol_id(4),
        Err(CannotCross::Parameter {
            name: "buffers".to_owned(),
            ty: held,
        }),
    );
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(
        selection
            .rejections
            .iter()
            .map(|rejection| (rejection.span, rejection.message.as_str()))
            .collect::<Vec<_>>(),
        [(
            span_id(40),
            "rydshift: the values of `item2` stay in the island, and `item4` cannot be an island function to reach into one: its parameter `buffers` is a `Vec<Buffer>`, and a `Buffer` stays in the island, and crosses with what holds it only where that is moved or lent to the island"
        )]
    );
}

/// A crate whose `item6` has no need and is set aside by name: crossable when `crosses`.
fn forced(crosses: bool) -> Classification {
    let candidate = if crosses {
        Ok(declared(
            Crossing::Bytes {
                params: Vec::new(),
                output: Given::ENCODED,
            },
            "lib.rs",
            Position::End,
        ))
    } else {
        Err(CannotCross::Generic)
    };
    Classification {
        candidates: BTreeMap::from([(symbol_id(6), candidate)]),
        reach: BTreeMap::from([(symbol_id(6), Reach::Everywhere)]),
        forced: BTreeSet::from([symbol_id(6)]),
        session: analysed(),
        ..Classification::default()
    }
}

#[test]
fn what_is_set_aside_by_name_is_an_island_function_whatever_it_needs() {
    let selection = select(&forced(true), &enabled(), &symbols());
    assert_eq!(selection.set_aside, ids(&[6]));
    assert!(selection.islands.contains_key(&symbol_id(6)));
    assert!(
        selection.rejections.is_empty(),
        "{:?}",
        selection.rejections
    );
}

#[test]
fn what_is_set_aside_by_name_and_cannot_cross_is_reported_at_it() {
    let selection = select(&forced(false), &enabled(), &symbols());
    assert_eq!(
        selection
            .rejections
            .iter()
            .map(|rejection| rejection.message.as_str())
            .collect::<Vec<_>>(),
        [
            "rydshift: `[island]` sets `item6` aside, and it cannot be an island function: it is generic"
        ]
    );
}

#[test]
fn what_is_set_aside_by_name_has_nowhere_to_go_without_islands() {
    let selection = select(&forced(true), &super::opt_in(&[]), &symbols());
    assert!(selection.set_aside.is_empty());
    assert_eq!(
        selection
            .rejections
            .iter()
            .map(|rejection| (rejection.message.as_str(), rejection.help.as_deref()))
            .collect::<Vec<_>>(),
        [(
            "rydshift: `[island]` sets `item6` aside, and this build has no islands",
            Some("opt in")
        )]
    );
}

/// A crate whose type `item2` has no need of its own, and `item6`, which needs the island and
/// gives a `&Metadata`, `item2`, whose fields do not cross as bytes.
fn seeding() -> Classification {
    Classification {
        needs: vec![item(6, 1, vec![site(Need::RawPointer, 9)])],
        candidates: BTreeMap::from([(
            symbol_id(6),
            Err(CannotCross::Output {
                ty: Uncrossed {
                    ty: "&'static str".to_owned(),
                    within: Some("&Metadata<'static>".to_owned()),
                    why: None,
                    seed: Some(symbol_id(2)),
                },
            }),
        )]),
        reach: BTreeMap::from([(symbol_id(6), Reach::Everywhere)]),
        session: analysed(),
        ..Classification::default()
    }
}

#[test]
fn a_type_of_the_crate_that_keeps_a_function_from_crossing_is_seeded() {
    let selection = select(&seeding(), &enabled(), &symbols());
    assert_eq!(selection.seeds, ids(&[2]));
    // Seeded, and held by a handle, its values stay in the island.
    let mut seeded = seeding();
    seeded.seeded = ids(&[2]);
    seeded.handles = BTreeMap::from([(
        symbol_id(2),
        Ok(HandleType {
            name: "Metadata".to_owned(),
            hosting: HandleHosting::Local {
                relay: Default::default(),
                place: place("metadata.rs", Position::End),
                lifetimes: 1,
            },
            exposed: true,
            copied: false,
            pointer: Pointer::Thin,
            instances: InstanceRecord::Unrecorded,
        }),
    )]);
    let selection = select(&seeded, &enabled(), &symbols());
    assert!(selection.seeds.is_empty());
    assert!(selection.set_aside.contains(&symbol_id(2)));
    assert!(selection.opaque.contains_key(&symbol_id(2)));
    // One that cannot be held by a handle is not seeded again, and keeps its values translated.
    seeded.handles = BTreeMap::from([(symbol_id(2), Err(Why::Local))]);
    let selection = select(&seeded, &enabled(), &symbols());
    assert!(selection.seeds.is_empty());
    assert!(!selection.set_aside.contains(&symbol_id(2)));
}

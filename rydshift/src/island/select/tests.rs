//! Selection, on classifications written by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::{Rejection, select};
use crate::codegen::traits::{
    Capabilities, HostImport, IslandHost, IslandSupport, IslandTarget, OptInHint,
};
use crate::ir::island::{Island, IslandParam, IslandSignature, Scalar};
use crate::ir::need::{Need, NeedSite};
use crate::ir::symbol::{ModuleId, SpanId, Symbol, SymbolId, SymbolTable};
use crate::ir::types::IntType;
use crate::island::classification::{
    Candidate, CannotCross, Classification, Home, ItemNeeds, Owner, Safety, Session,
};
use crate::island::manifest::{Injection, LayoutFact, Position};

fn site(need: Need, span: usize) -> NeedSite {
    NeedSite {
        need,
        span: SpanId(span),
    }
}

fn item(symbol: usize, module: usize, sites: Vec<NeedSite>) -> ItemNeeds {
    ItemNeeds {
        owner: Owner::Item(SymbolId(symbol)),
        module: ModuleId(module),
        sites,
    }
}

fn module(module: usize, sites: Vec<NeedSite>) -> ItemNeeds {
    ItemNeeds {
        owner: Owner::Module(ModuleId(module)),
        module: ModuleId(module),
        sites,
    }
}

/// Ten items named `item0` to `item9`.
fn symbols() -> SymbolTable {
    let mut table = SymbolTable::default();
    for index in 0..10 {
        table.add(Symbol {
            name: format!("item{index}"),
            module: ModuleId(1),
            span: SpanId(0),
        });
    }
    table
}

fn classification() -> Classification {
    Classification {
        needs: vec![
            item(
                3,
                1,
                vec![site(Need::RawPointer, 7), site(Need::Transmute, 8)],
            ),
            module(2, vec![site(Need::ForeignItem, 9)]),
        ],
        ..Classification::default()
    }
}

fn opt_in(expresses: &[Need]) -> Capabilities {
    Capabilities {
        expresses: expresses.iter().copied().collect(),
        islands: IslandSupport::OptIn(OptInHint {
            error: |need| format!("no {} without the opt-in", need.plural()),
            help: "opt in",
        }),
    }
}

fn enabled() -> Capabilities {
    Capabilities {
        expresses: BTreeSet::new(),
        islands: IslandSupport::Enabled(IslandHost {
            target: IslandTarget::Wasm32Wasip1,
            provides: vec![HostImport {
                module: "host".to_owned(),
                name: "write".to_owned(),
            }],
        }),
    }
}

/// A crate analysed where a pointer is 64 bits, with overflow checks and no debug assertions.
fn analysed() -> Session {
    Session {
        root: Some(PathBuf::from("lib.rs")),
        pointer_width: 64,
        overflow_checks: true,
        debug_assertions: false,
    }
}

/// A candidate with `signature` whose module ends at `position` of `file`.
fn declared(signature: IslandSignature, file: &str, position: Position) -> Candidate {
    Candidate {
        signature,
        home: Home {
            file: PathBuf::from(file),
            position,
            function: "declared".to_owned(),
            safety: Safety::Safe,
        },
    }
}

fn rejected(span: usize, module: usize, message: &str, note: Option<&str>) -> Rejection {
    Rejection {
        span: SpanId(span),
        module: ModuleId(module),
        message: message.to_owned(),
        help: Some("opt in".to_owned()),
        note: note.map(str::to_owned),
    }
}

fn refused(span: usize, message: &str) -> Rejection {
    Rejection {
        span: SpanId(span),
        module: ModuleId(1),
        message: message.to_owned(),
        help: None,
        note: None,
    }
}

fn ids(ids: &[usize]) -> BTreeSet<SymbolId> {
    ids.iter().copied().map(SymbolId).collect()
}

fn takes(scalar: Scalar) -> IslandSignature {
    IslandSignature {
        params: vec![IslandParam {
            name: "value".to_owned(),
            scalar,
        }],
        output: Some(Scalar::Bool),
    }
}

#[test]
fn an_item_with_an_unexpressed_need_is_set_aside_and_each_need_rejected() {
    let selection = select(&classification(), &opt_in(&[]), &symbols());
    assert_eq!(selection.set_aside, ids(&[3]));
    assert!(selection.islands.is_empty());
    assert_eq!(
        selection.rejections,
        vec![
            rejected(7, 1, "no raw pointers without the opt-in", None),
            rejected(8, 1, "no `transmute` calls without the opt-in", None),
            rejected(9, 2, "no foreign items without the opt-in", None),
        ]
    );
}

#[test]
fn what_the_back_end_expresses_is_left_to_it() {
    let selection = select(
        &classification(),
        &opt_in(&[Need::RawPointer, Need::Transmute, Need::ForeignItem]),
        &symbols(),
    );
    assert!(selection.set_aside.is_empty());
    assert!(selection.rejections.is_empty());
    let partly = select(&classification(), &opt_in(&[Need::RawPointer]), &symbols());
    assert_eq!(partly.set_aside, ids(&[3]));
    assert_eq!(partly.rejections.len(), 2);
}

#[test]
fn a_need_is_reported_once_where_it_first_appears_with_a_count_of_the_rest() {
    let repeated = Classification {
        needs: vec![
            item(
                4,
                1,
                vec![
                    site(Need::RawPointer, 10),
                    site(Need::Transmute, 11),
                    site(Need::RawPointer, 12),
                    site(Need::RawPointer, 13),
                ],
            ),
            module(
                5,
                vec![site(Need::ForeignItem, 20), site(Need::ForeignItem, 21)],
            ),
        ],
        ..Classification::default()
    };
    assert_eq!(
        select(&repeated, &opt_in(&[]), &symbols()).rejections,
        vec![
            rejected(
                10,
                1,
                "no raw pointers without the opt-in",
                Some("2 more uses in this item are not shown")
            ),
            rejected(11, 1, "no `transmute` calls without the opt-in", None),
            rejected(
                20,
                5,
                "no foreign items without the opt-in",
                Some("1 more use in this module is not shown")
            ),
        ]
    );
    // What the back end expresses is neither reported nor counted among the rest.
    assert_eq!(
        select(&repeated, &opt_in(&[Need::RawPointer]), &symbols()).rejections,
        vec![
            rejected(11, 1, "no `transmute` calls without the opt-in", None),
            rejected(
                20,
                5,
                "no foreign items without the opt-in",
                Some("1 more use in this module is not shown")
            ),
        ]
    );
}

/// `1` is written in `2`, which is written in `3`; `7` is written in `8`. Only `1` has a
/// need, and `9` stands alone with one.
fn nested() -> Classification {
    Classification {
        needs: vec![
            item(1, 1, vec![site(Need::LayoutQuery, 30)]),
            item(9, 1, vec![site(Need::RawPointer, 31)]),
        ],
        enclosing: BTreeMap::from([
            (SymbolId(1), SymbolId(2)),
            (SymbolId(2), SymbolId(3)),
            (SymbolId(7), SymbolId(8)),
        ]),
        ..Classification::default()
    }
}

#[test]
fn a_need_in_a_nested_item_sets_aside_every_item_around_it() {
    let selection = select(&nested(), &opt_in(&[]), &symbols());
    // `1` for its own need, then `2` and `3` around it. `7` and `8` need nothing, and
    // being nested alone sets nothing aside.
    assert_eq!(selection.set_aside, ids(&[1, 2, 3, 9]));
    // The items around it are not reported again: the need is where it is.
    assert_eq!(
        selection.rejections,
        vec![
            rejected(30, 1, "no memory layout queries without the opt-in", None),
            rejected(31, 1, "no raw pointers without the opt-in", None),
        ]
    );
}

#[test]
fn a_need_the_back_end_expresses_sets_aside_nothing_around_it() {
    let selection = select(&nested(), &opt_in(&[Need::LayoutQuery]), &symbols());
    assert_eq!(selection.set_aside, ids(&[9]));
}

#[test]
fn the_outermost_item_is_the_island_and_nothing_in_it_is_reported() {
    let mut crate_facts = nested();
    crate_facts.session = analysed();
    crate_facts.candidates = BTreeMap::from([
        (SymbolId(1), Err(CannotCross::Generic)),
        (
            SymbolId(3),
            Ok(declared(
                takes(Scalar::Int(IntType::I32)),
                "a.rs",
                Position::End,
            )),
        ),
        (
            SymbolId(9),
            Ok(declared(takes(Scalar::Char), "a.rs", Position::Brace(40))),
        ),
    ]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    // What is written in an island goes with it, whatever it could have been alone.
    assert_eq!(selection.set_aside, ids(&[1, 2, 3, 9]));
    assert_eq!(
        selection.islands,
        BTreeMap::from([
            (
                SymbolId(3),
                Island {
                    export: "__rydshift_island_3".to_owned(),
                    signature: takes(Scalar::Int(IntType::I32)),
                }
            ),
            (
                SymbolId(9),
                Island {
                    export: "__rydshift_island_9".to_owned(),
                    signature: takes(Scalar::Char),
                }
            ),
        ])
    );
    assert!(selection.rejections.is_empty());
}

#[test]
fn the_build_exports_each_island_from_its_module_and_gives_the_root_what_they_stand_on() {
    let mut crate_facts = nested();
    crate_facts.session = analysed();
    crate_facts.candidates = BTreeMap::from([
        (
            SymbolId(3),
            Ok(declared(
                takes(Scalar::Int(IntType::I32)),
                "a.rs",
                Position::End,
            )),
        ),
        (
            SymbolId(9),
            Ok(declared(takes(Scalar::Char), "a.rs", Position::Brace(40))),
        ),
    ]);
    crate_facts.layouts = vec![LayoutFact {
        file: PathBuf::from("a.rs"),
        line: 3,
        column: 4,
        ty: "u64".to_owned(),
        answer: "8 bytes".to_owned(),
    }];
    let selection = select(&crate_facts, &enabled(), &symbols());
    let build = selection.build.as_ref();
    assert_eq!(
        build.map(|build| &build.layouts),
        Some(&crate_facts.layouts),
        "what the crate asks of layouts goes with the build"
    );
    assert_eq!(
        build.map(|build| build.exports.clone()),
        Some(vec![
            "__rydshift_island_3".to_owned(),
            "__rydshift_island_9".to_owned()
        ])
    );
    assert_eq!(
        build.map(|build| (build.overflow_checks, build.debug_assertions)),
        Some((true, false))
    );
    assert_eq!(
        build.map(|build| build.provides.len()),
        Some(1),
        "what the host provides goes with the build"
    );
    let placed: Vec<(PathBuf, Position)> = build
        .map(|build| {
            build
                .injections
                .iter()
                .map(|injection| (injection.file.clone(), injection.position))
                .collect()
        })
        .unwrap_or_default();
    // Two modules of one file each get their own exports, and the root comes last.
    assert_eq!(
        placed,
        vec![
            (PathBuf::from("a.rs"), Position::Brace(40)),
            (PathBuf::from("a.rs"), Position::End),
            (PathBuf::from("lib.rs"), Position::End),
        ]
    );
    let sources: Vec<&str> = build
        .map(|build| {
            build
                .injections
                .iter()
                .map(|injection: &Injection| injection.source.as_str())
                .collect()
        })
        .unwrap_or_default();
    assert!(
        matches!(sources.as_slice(), [in_braces, at_end, support]
            if in_braces.contains("__rydshift_island_9") && in_braces.contains("super::declared(")
                && at_end.contains("__rydshift_island_3") && at_end.contains("super::declared(")
                && support.starts_with("mod __rydshift_support {")),
        "{sources:?}"
    );
}

#[test]
fn a_crate_whose_root_is_no_file_has_no_island() {
    let mut crate_facts = nested();
    crate_facts.session = Session {
        root: None,
        ..analysed()
    };
    crate_facts.candidates = BTreeMap::from([(
        SymbolId(3),
        Ok(declared(
            takes(Scalar::Int(IntType::I32)),
            "a.rs",
            Position::End,
        )),
    )]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert!(selection.islands.is_empty());
    assert_eq!(selection.build, None);
    assert_eq!(
        selection
            .rejections
            .first()
            .map(|first| first.message.as_str()),
        Some(
            "rydshift: memory layout queries need an island, and `item3` cannot be one: the module it is declared in has no source file"
        )
    );
}

#[test]
fn an_item_that_cannot_be_an_island_has_its_needs_reported_with_the_reason() {
    let mut crate_facts = nested();
    crate_facts.session = analysed();
    crate_facts.candidates = BTreeMap::from([
        (SymbolId(3), Err(CannotCross::Async)),
        (
            SymbolId(9),
            Ok(declared(
                takes(Scalar::Int(IntType::Usize)),
                "a.rs",
                Position::End,
            )),
        ),
    ]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert!(selection.islands.is_empty());
    assert_eq!(selection.set_aside, ids(&[1, 2, 3, 9]));
    assert_eq!(
        selection.rejections,
        vec![
            refused(
                30,
                "rydshift: memory layout queries need an island, and `item3` cannot be one: it is `async`"
            ),
            refused(
                31,
                "rydshift: raw pointers need an island, and `item9` cannot be one: a `usize` is 64 bits where the crate is analysed and 32 in the island"
            ),
        ]
    );
}

#[test]
fn an_item_nothing_is_known_of_is_not_a_function() {
    let mut crate_facts = nested();
    crate_facts.session = analysed();
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert!(selection.islands.is_empty());
    assert_eq!(
        selection
            .rejections
            .first()
            .map(|first| first.message.as_str()),
        Some(
            "rydshift: memory layout queries need an island, and `item3` cannot be one: it is not a function"
        )
    );
}

#[test]
fn a_declaration_that_is_no_item_goes_into_the_island_unreported() {
    let declared = Classification {
        needs: vec![module(2, vec![site(Need::ForeignItem, 9)])],
        ..Classification::default()
    };
    let selection = select(&declared, &enabled(), &symbols());
    assert!(selection.set_aside.is_empty());
    assert!(selection.rejections.is_empty());
}

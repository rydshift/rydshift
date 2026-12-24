//! Selection, on classifications written by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::{Entry, Export, Rejection, Through, select};
use crate::TableGroup;
use crate::backend::{
    Capabilities, CrateType, IslandArtifact, IslandHost, IslandMemory, IslandSupport, IslandTarget,
    LayoutHanding, OptInHint,
};
use crate::island::classification::crossing::Crossing;
use crate::island::classification::homes::{Home, Located, Place, Safety};
use crate::island::classification::{
    Audience, Candidate, Classification, Hosting, ItemNeeds, Owner, Session,
};
use crate::island::home::{Convention, DirectParam, ReadOrder, Scalar};
use crate::island::manifest::{Position, Unit};
use crate::need::{Need, NeedSite};
use crate::symbol::{CrateKey, ModuleId, SpanId, Symbol, SymbolId, SymbolTable};
use crate::translation::Panics;

/// The crate every id of these tests is of.
pub(super) const KRATE: CrateKey = CrateKey(0);

pub(super) fn symbol_id(index: usize) -> SymbolId {
    SymbolId {
        krate: KRATE,
        index,
    }
}

pub(super) fn module_id(index: usize) -> ModuleId {
    ModuleId {
        krate: KRATE,
        index,
    }
}

pub(super) fn span_id(index: usize) -> SpanId {
    SpanId {
        krate: KRATE,
        index,
    }
}

pub(super) fn site(need: Need, span: usize) -> NeedSite {
    NeedSite {
        need,
        span: span_id(span),
    }
}

pub(super) fn item(symbol: usize, module: usize, sites: Vec<NeedSite>) -> ItemNeeds {
    ItemNeeds {
        owner: Owner::Item(symbol_id(symbol)),
        module: module_id(module),
        sites,
    }
}

pub(super) fn module(module: usize, sites: Vec<NeedSite>) -> ItemNeeds {
    ItemNeeds {
        owner: Owner::Module(module_id(module)),
        module: module_id(module),
        sites,
    }
}

/// Ten items named `item0` to `item9`.
pub(super) fn symbols() -> SymbolTable {
    let mut table = SymbolTable::new(KRATE);
    for index in 0..10 {
        table.add(Symbol {
            name: format!("item{index}"),
            module: module_id(1),
            span: span_id(0),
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

pub(super) fn opt_in(expresses: &[Need]) -> Capabilities {
    Capabilities {
        name: "test".to_owned(),
        version: "0.0.0".to_owned(),
        ir_version: crate::plugin::IR_VERSION.to_owned(),
        conventions: 1,
        decisions: Vec::new(),
        hosts: BTreeSet::new(),
        expresses: expresses.iter().copied().collect(),
        layouts: LayoutHanding::Whole,
        islands: IslandSupport::OptIn(OptInHint {
            error: "no {need} without the opt-in".to_owned(),
            help: "opt in".to_owned(),
        }),
    }
}

/// A target of 32-bit pointers rustc builds islands for as libraries to load.
fn target(triple: &str) -> IslandTarget {
    let artifact = |crate_type| IslandArtifact {
        crate_type,
        flags: Vec::new(),
        prefix: String::new(),
        suffix: ".wasm".to_owned(),
    };
    IslandTarget {
        triple: triple.to_owned(),
        pointer_width: 32,
        widens: None,
        library: artifact(Some(CrateType::Cdylib)),
        binary: artifact(None),
    }
}

pub(super) fn enabled() -> Capabilities {
    Capabilities {
        name: "test".to_owned(),
        version: "0.0.0".to_owned(),
        ir_version: crate::plugin::IR_VERSION.to_owned(),
        conventions: 1,
        decisions: Vec::new(),
        hosts: BTreeSet::new(),
        expresses: BTreeSet::new(),
        layouts: LayoutHanding::Whole,
        islands: IslandSupport::Enabled(Box::new(IslandHost {
            target: target("wasm32-wasip1"),
            threaded: target("wasm32-wasip1-threads"),
            memory: IslandMemory::Apart,
        })),
    }
}

/// A crate analysed where a pointer is 64 bits, with overflow checks and no debug assertions.
pub(super) fn analysed() -> Session {
    Session {
        crate_name: "fixture".to_owned(),
        identity: "fixture".to_owned(),
        unit: Unit::Library,
        root: Some(PathBuf::from("lib.rs")),
        pointer_width: 64,
        atomic_width: 64,
        table_group: TableGroup::Wide,
        numbering: crate::island::numbering::Numbering::default(),
        overflow_checks: true,
        debug_assertions: false,
        panics: Panics::Throw,
        hosts: Hosting::Itself,
        audience: Audience::Crates,
    }
}

pub(super) fn place(file: &str, position: Position) -> Place {
    Place {
        file: PathBuf::from(file),
        position,
    }
}

/// A candidate with `crossing` whose module ends at `position` of `file`.
pub(super) fn declared(crossing: Crossing, file: &str, position: Position) -> Candidate {
    Candidate {
        names: vec!["value".to_owned()],
        crossing,
        order: ReadOrder::default(),
        lent_values: Default::default(),
        lent_layouts: Vec::new(),
        home: Home {
            relay: Default::default(),
            place: place(file, position),
            function: "super::declared".to_owned(),
            safety: Safety::Safe,
            located: Located::Own,
        },
        pointer_sized: None,
        records: BTreeSet::new(),
        handles: BTreeSet::new(),
        proxies: Default::default(),
        aliases: Default::default(),
    }
}

fn rejected(
    owner: Owner,
    span: usize,
    module: usize,
    message: &str,
    note: Option<&str>,
) -> Rejection {
    Rejection {
        owner,
        span: span_id(span),
        module: module_id(module),
        message: message.to_owned(),
        help: Some("opt in".to_owned()),
        note: note.map(str::to_owned),
    }
}

pub(super) fn refused(owner: Owner, span: usize, message: &str) -> Rejection {
    Rejection {
        owner,
        span: span_id(span),
        module: module_id(1),
        message: message.to_owned(),
        help: None,
        note: None,
    }
}

pub(super) fn ids(ids: &[usize]) -> BTreeSet<SymbolId> {
    ids.iter().copied().map(symbol_id).collect()
}

/// A function of one scalar that gives a `bool`, each crossing as itself.
pub(super) fn takes(scalar: Scalar) -> Crossing {
    Crossing::Direct {
        params: vec![DirectParam::Scalar(scalar)],
        output: Some(Scalar::Bool),
    }
}

/// The export selection leaves for the symbol `symbol` when its values cross as themselves.
pub(super) fn direct(symbol: usize) -> Export {
    Export {
        symbol: symbol_id(symbol),
        through: Through::Whole {
            entry: Entry {
                name: format!("rydshift:lib:fixture:island:{symbol}"),
                convention: Convention::Direct,
                order: ReadOrder::default(),
                goes_home: Vec::new(),
                lent_text: crate::island::home::LentText::Copied,
                lent_values: Default::default(),
                lent_layouts: Vec::new(),
                params: vec!["value".to_owned()],
            },
            forwarded: Vec::new(),
        },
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
            rejected(
                Owner::Item(symbol_id(3)),
                7,
                1,
                "no raw pointers without the opt-in",
                None
            ),
            rejected(
                Owner::Item(symbol_id(3)),
                8,
                1,
                "no `transmute` calls without the opt-in",
                None
            ),
            rejected(
                Owner::Module(module_id(2)),
                9,
                2,
                "no foreign items without the opt-in",
                None
            ),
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
                Owner::Item(symbol_id(4)),
                10,
                1,
                "no raw pointers without the opt-in",
                Some("2 more uses in this item are not shown")
            ),
            rejected(
                Owner::Item(symbol_id(4)),
                11,
                1,
                "no `transmute` calls without the opt-in",
                None
            ),
            rejected(
                Owner::Module(module_id(5)),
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
            rejected(
                Owner::Item(symbol_id(4)),
                11,
                1,
                "no `transmute` calls without the opt-in",
                None
            ),
            rejected(
                Owner::Module(module_id(5)),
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
pub(super) fn nested() -> Classification {
    Classification {
        needs: vec![
            item(1, 1, vec![site(Need::LayoutQuery, 30)]),
            item(9, 1, vec![site(Need::RawPointer, 31)]),
        ],
        enclosing: BTreeMap::from([
            (symbol_id(1), symbol_id(2)),
            (symbol_id(2), symbol_id(3)),
            (symbol_id(7), symbol_id(8)),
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
            rejected(
                Owner::Item(symbol_id(1)),
                30,
                1,
                "no memory layout queries without the opt-in",
                None
            ),
            rejected(
                Owner::Item(symbol_id(9)),
                31,
                1,
                "no raw pointers without the opt-in",
                None
            ),
        ]
    );
}

#[test]
fn a_need_the_back_end_expresses_sets_aside_nothing_around_it() {
    let selection = select(&nested(), &opt_in(&[Need::LayoutQuery]), &symbols());
    assert_eq!(selection.set_aside, ids(&[9]));
}

mod constructors;
mod handles;
mod hosting;
mod instances;
mod instantiated;
mod islands;
mod shared;
mod widths;

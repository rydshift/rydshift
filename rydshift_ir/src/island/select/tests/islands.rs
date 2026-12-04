//! Selection where the back end has islands: what is reached through an export, what the
//! island's build is told, and what needs neither.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::{
    analysed, declared, direct, enabled, ids, module, module_id, nested, place, refused, site,
    symbol_id, symbols, takes,
};
use crate::island::classification::Hosting;
use crate::island::classification::crossing::{Crossing, Given, Lend};
use crate::island::classification::records::{
    Fields, Record, RecordCodec, RecordCrossing, RecordKey, RecordShape, Ways, Writer,
};
use crate::island::classification::refusals::CannotCross;
use crate::island::classification::{Candidate, Classification, Owner, Reach, Session};
use crate::island::home::{Convention, Scalar};
use crate::island::manifest::{Hosted, Injection, LayoutFact, Position};
use crate::island::select::{Export, select};
use crate::need::Need;
use crate::symbol::SymbolId;
use crate::types::IntType;

#[test]
fn the_outermost_item_is_the_island_and_nothing_in_it_is_reported() {
    let mut crate_facts = nested();
    crate_facts.session = analysed();
    crate_facts.candidates = BTreeMap::from([
        (symbol_id(1), Err(CannotCross::Generic)),
        (
            symbol_id(3),
            Ok(declared(
                takes(Scalar::Int(IntType::I32)),
                "a.rs",
                Position::End,
            )),
        ),
        (
            symbol_id(9),
            Ok(declared(takes(Scalar::Char), "a.rs", Position::Brace(40))),
        ),
    ]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    // What is written in an island goes with it, whatever it could have been alone.
    assert_eq!(selection.set_aside, ids(&[1, 2, 3, 9]));
    assert_eq!(
        selection.islands,
        BTreeMap::from([(symbol_id(3), direct(3)), (symbol_id(9), direct(9)),])
    );
    assert!(selection.rejections.is_empty());
}

#[test]
fn the_build_exports_each_island_from_its_module_and_gives_the_root_what_they_stand_on() {
    let mut crate_facts = nested();
    crate_facts.session = analysed();
    crate_facts.candidates = BTreeMap::from([
        (
            symbol_id(3),
            Ok(declared(
                takes(Scalar::Int(IntType::I32)),
                "a.rs",
                Position::End,
            )),
        ),
        (
            symbol_id(9),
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
    // The codec, the table of payloads and the support's exports are written into the root with
    // the support, and the codec's files are put beside the root.
    let last_four: Vec<&str> = build
        .map(|build| {
            build
                .injections
                .iter()
                .rev()
                .take(4)
                .map(|injection| injection.source.get(..22).unwrap_or(&injection.source))
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        last_four,
        [
            "mod __rydshift_entries",
            "#[doc(hidden)] pub mod",
            "#[doc(hidden)] pub mod",
            "mod __rydshift_support"
        ]
    );
    let files: Vec<PathBuf> = build
        .into_iter()
        .flat_map(|build| &build.files)
        .map(|file| file.path.clone())
        .collect();
    assert_eq!(
        files,
        [
            "mod.rs",
            "boxed.rs",
            "composed.rs",
            "error.rs",
            "forget.rs",
            "format.rs",
            "give.rs",
            "handle.rs",
            "interned.rs",
            "io.rs",
            "lend.rs",
            "messages.rs",
            "ordered.rs",
            "paths.rs",
            "payload.rs"
        ]
        .map(|name| PathBuf::from("__rydshift_wire").join(name))
    );
    assert_eq!(
        build.map(|build| build.exports.clone()),
        Some(vec![
            "rydshift:lib:fixture:island:3".to_owned(),
            "rydshift:lib:fixture:island:9".to_owned()
        ])
    );
    assert_eq!(
        build.map(|build| (build.overflow_checks, build.debug_assertions)),
        Some((true, false))
    );
    assert_eq!(
        build.map(|build| (build.target.triple.as_str(), build.threads)),
        Some(("wasm32-wasip1", false)),
        "the island is compiled for the host's target, without threads"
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
    // Two modules of one file each get their own exports, and the root comes last, with
    // what the exports stand on, the codec and the table of payloads, which holds none.
    assert_eq!(
        placed,
        vec![
            (PathBuf::from("a.rs"), Position::Brace(40)),
            (PathBuf::from("a.rs"), Position::End),
            (PathBuf::from("lib.rs"), Position::End),
            (PathBuf::from("lib.rs"), Position::End),
            (PathBuf::from("lib.rs"), Position::End),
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
        matches!(sources.as_slice(), [in_braces, at_end, support, wire, payloads, entries]
            if in_braces.contains("rydshift:lib:fixture:island:9") && in_braces.contains("super::declared(")
                && at_end.contains("rydshift:lib:fixture:island:3") && at_end.contains("super::declared(")
                && support.starts_with("mod __rydshift_support {")
                && *wire == "#[doc(hidden)] pub mod __rydshift_wire;"
                && *payloads == "#[doc(hidden)] pub mod __rydshift_payloads { pub static PAYLOADS: &[crate::__rydshift_wire::payload::Payload] = &[]; }"
                && entries.contains("rydshift:lib:fixture:outcome")),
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
        symbol_id(3),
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
        (symbol_id(3), Err(CannotCross::Async)),
        (
            symbol_id(9),
            Ok(Candidate {
                pointer_sized: Some("usize".to_owned()),
                ..declared(takes(Scalar::Int(IntType::Usize)), "a.rs", Position::End)
            }),
        ),
    ]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert!(selection.islands.is_empty());
    assert_eq!(selection.set_aside, ids(&[1, 2, 3, 9]));
    assert_eq!(
        selection.rejections,
        vec![
            refused(
                Owner::Item(symbol_id(1)),
                30,
                "rydshift: memory layout queries need an island, and `item3` cannot be one: it is `async`"
            ),
            refused(
                Owner::Item(symbol_id(9)),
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

/// A record of plain data named `name`, declared at the end of `file`, whose codec reaches `uses`.
fn plain(name: &str, file: &str, uses: &[RecordKey]) -> Record {
    Record {
        name: name.to_owned(),
        parameters: Vec::new(),
        bounds: Vec::new(),
        place: place(file, Position::End),
        codec: RecordCodec::Fields {
            shape: RecordShape::Struct(Fields::Tuple(1)),
            crossing: RecordCrossing::Bytes { ways: Ways::Both },
        },
        uses: uses.iter().cloned().collect(),
    }
}

#[test]
fn a_struct_that_crosses_has_its_codec_written_once_with_those_it_reaches() {
    let mut crate_facts = nested();
    crate_facts.session = analysed();
    let own = |index: usize| RecordKey {
        symbol: symbol_id(index),
        writer: Writer::Own,
    };
    let parser = Writer::Linked {
        crate_name: "parser".to_owned(),
        root: PathBuf::from("parser/lib.rs"),
    };
    let hosted = RecordKey {
        symbol: symbol_id(8),
        writer: parser.clone(),
    };
    // A `Row` holds a `Cell`, and a linked crate's `Error` only that crate can build.
    let row = plain("super::Row", "rows.rs", &[own(7), hosted.clone()]);
    let cell = plain("super::Cell", "rows.rs", &[]);
    let error = plain("super::Error", "parser/error.rs", &[]);
    let unused = plain("super::Unused", "rows.rs", &[]);
    crate_facts.records = BTreeMap::from([
        (own(5), row.clone()),
        (own(6), unused),
        (own(7), cell.clone()),
        (hosted, error.clone()),
    ]);
    let in_bytes = |file: &str| Candidate {
        records: BTreeSet::from([own(5)]),
        ..declared(
            Crossing::Bytes {
                params: vec![Lend::Owned],
                output: Given::Encoded,
            },
            file,
            Position::End,
        )
    };
    crate_facts.candidates = BTreeMap::from([
        (symbol_id(3), Ok(in_bytes("a.rs"))),
        (symbol_id(9), Ok(in_bytes("b.rs"))),
    ]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert_eq!(
        selection.islands.get(&symbol_id(3)),
        Some(&Export {
            symbol: symbol_id(3),
            name: "rydshift:lib:fixture:island:3".to_owned(),
            convention: Convention::Bytes,
            params: vec!["value".to_owned()],
        })
    );
    let Some(build) = selection.build else {
        panic!("the crate has an island");
    };
    // Two functions take a `Row`, and its codec is written once, with the `Cell` it holds. A
    // struct no island function reaches has none, and the `Error` is written into its crate.
    assert_eq!(
        build.records,
        vec![(symbol_id(5), row), (symbol_id(7), cell)]
    );
    assert_eq!(
        build.hosted,
        vec![Hosted {
            crate_name: "parser".to_owned(),
            root: PathBuf::from("parser/lib.rs"),
            records: vec![(symbol_id(8), error)],
        }]
    );
    let files: Vec<PathBuf> = build
        .injections
        .iter()
        .map(|injection| injection.file.clone())
        .collect();
    assert_eq!(
        files,
        ["a.rs", "b.rs", "lib.rs", "lib.rs", "lib.rs", "lib.rs"].map(PathBuf::from)
    );
}

/// The classification of `nested` with item 9, which cannot cross, reached as `reach` says.
fn helper(reach: Reach) -> Classification {
    let mut crate_facts = nested();
    crate_facts.session = analysed();
    crate_facts.candidates = BTreeMap::from([
        (
            symbol_id(3),
            Ok(declared(
                takes(Scalar::Int(IntType::I32)),
                "a.rs",
                Position::End,
            )),
        ),
        (symbol_id(9), Err(CannotCross::Generic)),
    ]);
    crate_facts.reach = BTreeMap::from([(symbol_id(9), reach)]);
    crate_facts
}

#[test]
fn what_only_island_code_names_needs_no_export_and_is_not_reported() {
    // Item 9 is named by item 3, an island, and by item 1, which is written in one.
    let named = BTreeSet::from([Owner::Item(symbol_id(3)), Owner::Item(symbol_id(1))]);
    let selection = select(&helper(Reach::Named(named)), &enabled(), &symbols());
    assert!(selection.rejections.is_empty());
    assert!(selection.set_aside.contains(&symbol_id(9)));
    assert_eq!(
        selection.islands.keys().copied().collect::<Vec<SymbolId>>(),
        vec![symbol_id(3)]
    );
    // What nothing names at all is reached by nothing.
    let unnamed = select(
        &helper(Reach::Named(BTreeSet::new())),
        &enabled(),
        &symbols(),
    );
    assert!(unnamed.rejections.is_empty());
}

#[test]
fn what_is_written_in_an_item_only_island_code_names_goes_with_it() {
    // Item 8 is named only by item 3, an island, and item 7 is written in item 8.
    let mut crate_facts = helper(Reach::Named(BTreeSet::new()));
    crate_facts.reach = BTreeMap::from([(
        symbol_id(8),
        Reach::Named(BTreeSet::from([Owner::Item(symbol_id(3))])),
    )]);
    let selection = select(&crate_facts, &enabled(), &symbols());
    assert!(selection.set_aside.contains(&symbol_id(8)));
    assert!(selection.set_aside.contains(&symbol_id(7)));
    // Written in an item that is translated, it is translated with it.
    let translated = select(
        &helper(Reach::Named(BTreeSet::new())),
        &enabled(),
        &symbols(),
    );
    assert!(!translated.set_aside.contains(&symbol_id(7)));
}

#[test]
fn what_translated_code_names_has_to_be_reached_through_an_export() {
    let refusal = "rydshift: raw pointers need an island, and `item9` cannot be one: it is generic";
    // Named only by items, its callers join the island and export it at their own types.
    let named = BTreeSet::from([Owner::Item(symbol_id(3)), Owner::Item(symbol_id(5))]);
    let mut promoted = helper(Reach::Named(named));
    promoted.candidates.insert(
        symbol_id(5),
        Ok(declared(
            takes(Scalar::Int(IntType::I32)),
            "a.rs",
            Position::End,
        )),
    );
    let selection = select(&promoted, &enabled(), &symbols());
    assert_eq!(selection.rejections, Vec::new());
    assert!(selection.set_aside.contains(&symbol_id(5)));
    assert!(selection.islands.contains_key(&symbol_id(5)));
    // What a module names outside any item is translated with the module.
    let by_a_module = BTreeSet::from([Owner::Module(module_id(1))]);
    let selection = select(&helper(Reach::Named(by_a_module)), &enabled(), &symbols());
    assert_eq!(
        selection.rejections,
        vec![refused(Owner::Item(symbol_id(9)), 31, refusal)]
    );
    let selection = select(&helper(Reach::Everywhere), &enabled(), &symbols());
    assert_eq!(
        selection.rejections,
        vec![refused(Owner::Item(symbol_id(9)), 31, refusal)]
    );
}

#[test]
fn a_crate_that_links_a_dependency_with_island_functions_has_an_island_of_its_own() {
    let mut hosting = Classification {
        session: analysed(),
        ..Classification::default()
    };
    let alone = select(&hosting, &enabled(), &symbols());
    assert!(alone.build.is_none());
    hosting.session.hosts = Hosting::Dependencies;
    let selection = select(&hosting, &enabled(), &symbols());
    let Some(build) = selection.build else {
        panic!("a crate that hosts its dependencies' island functions has no island");
    };
    // It exports none of its own, and what every export stands on is written into its root.
    assert!(build.exports.is_empty());
    assert!(
        build
            .injections
            .iter()
            .any(|injection| injection.file == std::path::Path::new("lib.rs"))
    );
}

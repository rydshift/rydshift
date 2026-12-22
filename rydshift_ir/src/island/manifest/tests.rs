//! Writing injected source into a crate's files, and merging what crates record.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::{Injection, LayoutFact, Misplaced, Position, inject, merge_records};
use crate::island::classification::homes::Place;
use crate::island::classification::records::{
    Celled, Fields, Record, RecordCodec, RecordCrossing, RecordKey, RecordShape, Ways, Writer,
};
use crate::symbol::{CrateKey, SymbolId};

fn symbol(index: usize) -> SymbolId {
    SymbolId {
        krate: CrateKey(3),
        index,
    }
}

/// The record of `Note`, written into its own crate, crossing as `codec` and reaching the
/// record of the symbol `uses`.
fn note(codec: RecordCodec, uses: usize) -> Record {
    Record {
        relay: Default::default(),
        name: "super::Note".to_owned(),
        parameters: Vec::new(),
        bounds: Vec::new(),
        through: Vec::new(),
        relays: BTreeSet::new(),
        run_lived: BTreeSet::new(),
        lasting: false,
        place: Place {
            file: PathBuf::from("notes.rs"),
            position: Position::End,
        },
        codec,
        uses: BTreeSet::from([RecordKey {
            symbol: symbol(uses),
            writer: Writer::Linked {
                crate_name: "notes".to_owned(),
                root: PathBuf::from("lib.rs"),
            },
        }]),
    }
}

fn fields(crossing: RecordCrossing) -> RecordCodec {
    RecordCodec::Fields {
        shape: RecordShape::Struct(Fields::Named(vec!["title".to_owned()])),
        crossing,
    }
}

#[test]
fn what_two_crates_write_into_a_third_is_one_codec_crossing_the_ways_of_both() {
    let lent = fields(RecordCrossing::Bytes { ways: Ways::Lent });
    let given = fields(RecordCrossing::Bytes { ways: Ways::Given });
    let mut records = vec![(symbol(0), note(lent, 1))];
    let lent_again = fields(RecordCrossing::Bytes { ways: Ways::Lent });
    assert_eq!(
        merge_records(
            &mut records,
            &[
                (symbol(0), note(given, 2)),
                (symbol(1), note(lent_again, 2))
            ],
        ),
        Ok(())
    );
    let [(first, merged), (second, _)] = records.as_slice() else {
        panic!("two records, one merged: {records:?}");
    };
    assert_eq!((*first, *second), (symbol(0), symbol(1)));
    assert_eq!(
        merged.crossing(),
        RecordCrossing::Bytes { ways: Ways::Both }
    );
    assert_eq!(
        merged.uses.iter().map(|key| key.symbol).collect::<Vec<_>>(),
        vec![symbol(1), symbol(2)]
    );
}

#[test]
fn a_type_two_crates_write_differently_is_a_bug() {
    let bytes = fields(RecordCrossing::Bytes { ways: Ways::Lent });
    let borrowing = fields(RecordCrossing::Borrowing {
        lifetimes: 1,
        ways: Ways::Lent,
        cells: Celled::Never,
    });
    let bridged = RecordCodec::Bridged {
        host: "crate::__rydshift_extern_notes::__rydshift_wire".to_owned(),
        ways: Ways::Lent,
    };
    for other in [borrowing, bridged] {
        let mut records = vec![(symbol(0), note(bytes.clone(), 1))];
        assert_eq!(
            merge_records(&mut records, &[(symbol(0), note(other, 1))]),
            Err("rydshift: two crates write the codec of `super::Note` differently; this is a bug in rydshift".to_owned())
        );
    }
}

fn injection(position: Position, source: &str) -> Injection {
    Injection {
        file: PathBuf::from("lib.rs"),
        position,
        source: source.to_owned(),
    }
}

fn asked(line: usize, ty: &str, answer: &str) -> LayoutFact {
    LayoutFact {
        file: PathBuf::from("lib.rs"),
        line,
        column: 4,
        ty: ty.to_owned(),
        answer: answer.to_owned(),
    }
}

#[test]
fn a_layout_asked_at_one_place_of_one_type_must_have_one_answer() {
    let island = asked(3, "usize", "4 bytes");
    assert!(island.is_asked_where(&asked(3, "usize", "8 bytes")));
    assert!(!island.is_asked_where(&asked(4, "usize", "8 bytes")));
    // One place in a macro asks of whatever type each use of the macro names.
    assert!(!island.is_asked_where(&asked(3, "u64", "8 bytes")));
    assert_eq!(island.disagreement(&asked(3, "usize", "4 bytes")), None);
    assert_eq!(
        island.disagreement(&asked(3, "usize", "8 bytes")),
        Some("rydshift: a `usize` is 4 bytes in the island and 8 bytes where the crate is analysed: what is asked of its layout here has two answers".to_owned())
    );
}

#[test]
fn source_at_the_end_follows_everything_on_a_line_of_its_own() {
    let text = "fn f() {}\n// no line break after this".to_owned();
    assert_eq!(
        inject(text, &[injection(Position::End, "mod added {}")]),
        Ok("fn f() {}\n// no line break after this\nmod added {}\n".to_owned())
    );
}

#[test]
fn source_at_a_brace_is_written_before_it_on_the_same_line() {
    let text = "mod a {\n    fn f() {}\n}\nfn after() {}\n".to_owned();
    assert_eq!(
        inject(text, &[injection(Position::Brace(22), "mod added {} ")]),
        Ok("mod a {\n    fn f() {}\nmod added {} }\nfn after() {}\n".to_owned())
    );
}

#[test]
fn several_braces_of_one_file_each_keep_their_place() {
    let text = "mod a {}\nmod b {}\n".to_owned();
    let injections = [
        injection(Position::Brace(7), "/* a */"),
        injection(Position::Brace(16), "/* b */"),
        injection(Position::End, "// end"),
    ];
    assert_eq!(
        inject(text, &injections),
        Ok("mod a {/* a */}\nmod b {/* b */}\n\n// end\n".to_owned())
    );
}

#[test]
fn what_is_written_before_one_brace_is_written_in_the_order_given() {
    let text = "mod a {}\n".to_owned();
    let injections = [
        injection(Position::Brace(7), "/* exports */"),
        injection(Position::Brace(7), "/* codecs */"),
    ];
    assert_eq!(
        inject(text, &injections),
        Ok("mod a {/* exports *//* codecs */}\n".to_owned())
    );
}

#[test]
fn a_byte_that_closes_nothing_is_refused() {
    let text = "mod a {}\n".to_owned();
    assert_eq!(
        inject(text.clone(), &[injection(Position::Brace(6), "x")]),
        Err(Misplaced::Brace { offset: 6 })
    );
    assert_eq!(
        inject(text, &[injection(Position::Brace(900), "x")]),
        Err(Misplaced::Brace { offset: 900 })
    );
}

#[test]
fn a_brace_inside_a_character_of_several_bytes_is_refused() {
    // The second byte of `é` is not a brace, and no byte of a longer character is one.
    let text = "// é\nmod a {}\n".to_owned();
    assert_eq!(
        inject(text, &[injection(Position::Brace(4), "x")]),
        Err(Misplaced::Brace { offset: 4 })
    );
}

#[test]
fn source_after_an_item_is_written_where_its_line_ends_but_for_a_comment() {
    let text = "mod a {\n    fn f() {} // f\n} fn after() {}\n".to_owned();
    assert_eq!(
        inject(text, &[injection(Position::After(21), " mod added {}")]),
        Ok("mod a {\n    fn f() {} mod added {} // f\n} fn after() {}\n".to_owned())
    );
}

#[test]
fn a_byte_with_code_after_it_on_its_line_is_refused_as_an_item_s_end() {
    let text = "mod a { fn f() {} } fn after() {}\n".to_owned();
    assert_eq!(
        inject(text.clone(), &[injection(Position::After(17), "x")]),
        Err(Misplaced::After { offset: 17 })
    );
    assert_eq!(
        inject(text, &[injection(Position::After(900), "x")]),
        Err(Misplaced::After { offset: 900 })
    );
}

#[test]
fn source_in_a_block_is_written_where_a_statement_s_line_ends() {
    let text = "fn f() {\n    struct Local;\n    let _ = 1;\n}\n".to_owned();
    let at = text.find("Local;").map_or(0, |at| at + "Local;".len());
    assert_eq!(
        inject(
            text,
            &[injection(
                Position::Block(u64::try_from(at).unwrap_or_default()),
                " const _: () = {};"
            )]
        ),
        Ok("fn f() {\n    struct Local; const _: () = {};\n    let _ = 1;\n}\n".to_owned())
    );
}

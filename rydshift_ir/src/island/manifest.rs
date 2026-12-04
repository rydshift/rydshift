//! What the build of a crate's island is told. The session that analysed the crate writes it;
//! the session that compiles the island and the build that checks the result read it.

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::classification::records::Record;
use crate::backend::IslandTarget;
use crate::call::TypeIdentity;
use crate::symbol::SymbolId;
use crate::translation::Panics;

/// Which target of a package a crate is.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Unit {
    #[default]
    Library,
    Binary,
}

/// The name the island of a program knows a crate of it by. A package's library and one of
/// its binaries may share a crate name, and are two crates of one program.
pub fn crate_key(unit: Unit, crate_name: &str) -> String {
    let unit = match unit {
        Unit::Library => "lib",
        Unit::Binary => "bin",
    };
    format!("{unit}:{crate_name}")
}

/// The file the manifest of a crate is kept in: a package's library and a binary of the same
/// name are two crates.
pub fn manifest_file_name(unit: Unit, crate_name: &str) -> String {
    let unit = match unit {
        Unit::Library => "lib",
        Unit::Binary => "bin",
    };
    format!("{unit}-{crate_name}.json")
}

/// The name an export of a crate's island has, which no other crate of the program uses.
pub fn export_name(key: &str, name: &str) -> String {
    format!("rydshift:{key}:{name}")
}

/// Where in a source file something is written in.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Position {
    /// At this byte of the file as it is on disk: the brace that closes a module written
    /// between braces.
    Brace(u64),
    /// After everything else in the file.
    End,
}

/// Source the island is compiled with that the crate does not have.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Injection {
    pub file: PathBuf,
    pub position: Position,
    pub source: String,
}

/// A source file the island is compiled with that is not on disk: a module of what the
/// exports stand on, which the session serves where the crate's module tree looks for it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct SourceFile {
    pub path: PathBuf,
    pub source: String,
}

/// Why source could not be written into a file: the file is not the one that was analysed.
#[derive(PartialEq, Eq, Debug)]
pub struct Misplaced {
    pub offset: u64,
}

impl fmt::Display for Misplaced {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "byte {} does not close a module, so the file changed after it was analysed",
            self.offset
        )
    }
}

/// `text`, the content of a file, with each of `injections` written in. Nothing is written
/// across a line: what follows a module's closing brace keeps its line, and only the brace
/// itself moves along its own.
pub fn inject(mut text: String, injections: &[Injection]) -> Result<String, Misplaced> {
    let mut braces: Vec<(u64, &str)> = injections
        .iter()
        .filter_map(|injection| match injection.position {
            Position::Brace(offset) => Some((offset, injection.source.as_str())),
            Position::End => None,
        })
        .collect();
    // From the last to the first, so that an offset is still where it was when it is used.
    braces.sort_by(|left, right| right.cmp(left));
    for (offset, source) in braces {
        let index = usize::try_from(offset).map_err(|_| Misplaced { offset })?;
        if text.as_bytes().get(index) != Some(&b'}') {
            return Err(Misplaced { offset });
        }
        text.insert_str(index, source);
    }
    for injection in injections {
        if injection.position == Position::End {
            // The file may end in a comment with no line break after it.
            text.push('\n');
            text.push_str(&injection.source);
            text.push('\n');
        }
    }
    Ok(text)
}

/// What a place in the crate asks of a type's layout, and the answer where a session
/// compiled the crate.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct LayoutFact {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
    /// The type, as Rust prints it.
    pub ty: String,
    /// What is asked there, answered: a phrase that finishes "the type is".
    pub answer: String,
}

impl LayoutFact {
    /// Whether `other` is of the same type asked at the same place.
    pub fn is_asked_where(&self, other: &LayoutFact) -> bool {
        self.file == other.file
            && self.line == other.line
            && self.column == other.column
            && self.ty == other.ty
    }

    /// What is wrong when `analysed` is this fact as the session that analysed the crate
    /// found it, and the two do not agree: a query of the layout has one answer in the
    /// island and another in the program the crate was analysed as.
    pub fn disagreement(&self, analysed: &LayoutFact) -> Option<String> {
        (self.answer != analysed.answer).then(|| {
            format!(
                "rydshift: a `{}` is {} in the island and {} where the crate is analysed: what is asked of its layout here has two answers",
                self.ty, self.answer, analysed.answer
            )
        })
    }
}

/// A function or a static the crate declares in an `extern` block, which an island takes from
/// its host: the module and name it is imported by, and where it is declared.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ForeignImport {
    pub module: String,
    pub name: String,
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

/// The codecs a crate's island writes into a linked crate: the types that only that crate can
/// build, which the crate's own codec writes and reads through that crate's.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Hosted {
    pub crate_name: String,
    /// The source file of the linked crate's root module.
    pub root: PathBuf,
    pub records: Vec<(SymbolId, Record)>,
}

/// `records` with each of `more` merged in: the codec of a type one crate writes crosses every
/// way any crate that writes it there needs.
pub fn merge_records(
    records: &mut Vec<(SymbolId, Record)>,
    more: &[(SymbolId, Record)],
) -> Result<(), String> {
    for (symbol, record) in more {
        match records.iter_mut().find(|(known, _)| known == symbol) {
            Some((_, known)) => known.merge(record)?,
            None => records.push((*symbol, record.clone())),
        }
    }
    Ok(())
}

/// What selection knows of the build of a crate's island: everything but what the crate is
/// and where the back end wants the result.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct IslandBuild {
    pub target: IslandTarget,
    /// Whether anything set aside runs threads, which every crate the island holds then shares.
    pub threads: bool,
    /// The widest atomic of the target the crate was analysed for.
    pub atomic_width: u64,
    pub overflow_checks: bool,
    pub debug_assertions: bool,
    pub panics: Panics,
    pub exports: Vec<String>,
    /// The source file of the crate's root module.
    pub root: PathBuf,
    pub injections: Vec<Injection>,
    pub files: Vec<SourceFile>,
    /// The structs and enums whose codecs are written into the crate.
    pub records: Vec<(SymbolId, Record)>,
    /// Those of them that cross as the payload of an `io::Error`, by rustc's identity of each.
    pub payloads: Vec<(SymbolId, TypeIdentity)>,
    /// What is written into linked crates.
    pub hosted: Vec<Hosted>,
    pub layouts: Vec<LayoutFact>,
    pub foreign: Vec<ForeignImport>,
}

impl IslandBuild {
    /// The manifest of the crate `crate_name`, whose island goes to `artifact` and whose
    /// generated code is the files of `output`.
    pub fn manifest(
        self,
        crate_name: String,
        unit: Unit,
        artifact: PathBuf,
        output: Vec<PathBuf>,
    ) -> Manifest {
        Manifest {
            crate_name,
            unit,
            target: self.target,
            threads: self.threads,
            atomic_width: self.atomic_width,
            overflow_checks: self.overflow_checks,
            debug_assertions: self.debug_assertions,
            panics: self.panics,
            artifact,
            exports: self.exports,
            root: self.root,
            injections: self.injections,
            files: self.files,
            records: self.records,
            hosted: self.hosted,
            layouts: self.layouts,
            foreign: self.foreign,
            output,
        }
    }
}

/// The build of one crate's island.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub crate_name: String,
    pub unit: Unit,
    pub target: IslandTarget,
    /// Whether anything set aside runs threads.
    pub threads: bool,
    /// The widest atomic of the target the crate was analysed for, in bits: the island answers
    /// `target_has_atomic` as that target does, or it is another program.
    pub atomic_width: u64,
    /// Whether the crate was analysed with overflow checks. The island is the same program
    /// only when it is compiled the same way.
    pub overflow_checks: bool,
    pub debug_assertions: bool,
    /// What a panic does: the island unwinds, or aborts as the rest of the program does.
    pub panics: Panics,
    /// Where the island goes, relative to the output directory.
    pub artifact: PathBuf,
    /// The export of every island function.
    pub exports: Vec<String>,
    /// The source file of the crate's root module.
    pub root: PathBuf,
    pub injections: Vec<Injection>,
    pub files: Vec<SourceFile>,
    /// The structs and enums whose codecs are written into the crate, its own and those of the
    /// crates that write into it.
    pub records: Vec<(SymbolId, Record)>,
    /// What the crate's island writes into linked crates.
    pub hosted: Vec<Hosted>,
    /// The layout of every type the crate asks the layout of, as it was analysed.
    pub layouts: Vec<LayoutFact>,
    /// What the crate declares in `extern` blocks.
    pub foreign: Vec<ForeignImport>,
    /// Every file generated for the crate, relative to the output directory: none is left
    /// when the island cannot be built, since none of the crate could run without it.
    pub output: Vec<PathBuf>,
}

impl Manifest {
    /// The file the manifest is kept in.
    pub fn file_name(&self) -> String {
        manifest_file_name(self.unit, &self.crate_name)
    }
}

/// What the island that holds the crates of `held` is compiled for: one with threads when any
/// of them runs threads, since they are one program in one memory, the target of the crate it
/// is built for, the last, otherwise.
pub fn held_target<'held>(held: &[&'held Manifest]) -> Option<&'held IslandTarget> {
    held.iter()
        .find(|manifest| manifest.threads)
        .or_else(|| held.last())
        .map(|manifest| &manifest.target)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use std::collections::BTreeSet;

    use super::{Injection, LayoutFact, Misplaced, Position, inject, merge_records};
    use crate::island::classification::homes::Place;
    use crate::island::classification::records::{
        Fields, Record, RecordCodec, RecordCrossing, RecordKey, RecordShape, Ways, Writer,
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
            name: "super::Note".to_owned(),
            parameters: Vec::new(),
            bounds: Vec::new(),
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
        });
        let bridged = RecordCodec::Bridged {
            host: "::notes::__rydshift_wire".to_owned(),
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
    fn a_byte_that_closes_nothing_is_refused() {
        let text = "mod a {}\n".to_owned();
        assert_eq!(
            inject(text.clone(), &[injection(Position::Brace(6), "x")]),
            Err(Misplaced { offset: 6 })
        );
        assert_eq!(
            inject(text, &[injection(Position::Brace(900), "x")]),
            Err(Misplaced { offset: 900 })
        );
    }

    #[test]
    fn a_brace_inside_a_character_of_several_bytes_is_refused() {
        // The second byte of `é` is not a brace, and no byte of a longer character is one.
        let text = "// é\nmod a {}\n".to_owned();
        assert_eq!(
            inject(text, &[injection(Position::Brace(4), "x")]),
            Err(Misplaced { offset: 4 })
        );
    }
}

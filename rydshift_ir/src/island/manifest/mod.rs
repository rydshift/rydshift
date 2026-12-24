//! What the build of a crate's island is told. The session that analysed the crate writes it;
//! the session that compiles the island and the build that checks the result read it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::classification::records::Record;
use super::numbering::Numbering;
use crate::TableGroup;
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

/// The name the island of a program knows a crate of it by, whose identity is `identity`
/// (`Origin::identity`). A package's library and one of its binaries may share a crate name, and
/// are two crates of one program.
pub fn crate_key(unit: Unit, identity: &str) -> String {
    let unit = match unit {
        Unit::Library => "lib",
        Unit::Binary => "bin",
    };
    format!("{unit}:{identity}")
}

/// The name the files of a build have for a crate of a package: its library and a binary of the
/// same name are two crates.
pub fn unit_name(unit: Unit, crate_name: &str) -> String {
    let unit = match unit {
        Unit::Library => "lib",
        Unit::Binary => "bin",
    };
    format!("{unit}-{crate_name}")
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
    /// At this byte of the file as it is on disk, after which its line holds nothing but blank
    /// space and a comment: the end of an item of a module written between braces, or of its
    /// opening brace, where the module's closing brace has code after it on its line.
    After(u64),
    /// The same, inside the body of a function: the end of an item or a statement of a block, where
    /// what is written is written as the block's own items.
    Block(u64),
    /// After everything else in the file.
    End,
    /// The module of the crate's island values, after everything else in the crate's root
    /// (`docs/whitepaper/generic-islands.md`).
    IslandValuesModule,
    /// Inside that module, before the brace that closes it.
    IslandValues,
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

/// Why source could not be written into a file.
#[derive(PartialEq, Eq, Debug)]
pub enum Misplaced {
    /// The byte does not close a module: the file is not the one that was analysed.
    Brace { offset: u64 },
    /// The byte has more than blank space and a comment after it on its line.
    After { offset: u64 },
    /// Source written into the module of island values, which the file is not given.
    IslandValues,
}

impl fmt::Display for Misplaced {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Misplaced::Brace { offset } => write!(
                formatter,
                "byte {offset} does not close a module, so the file changed after it was analysed"
            ),
            Misplaced::After { offset } => write!(
                formatter,
                "byte {offset} does not end an item's line, so the file changed after it was analysed"
            ),
            Misplaced::IslandValues => formatter.write_str(
                "source is written into the module of island values of a file that is not given that module; this is a bug in rydshift",
            ),
        }
    }
}

/// `text`, the content of a file, with each of `injections` written in. Nothing is written
/// across a line: what follows a module's closing brace keeps its line, and only the brace
/// itself moves along its own.
pub fn inject(mut text: String, injections: &[Injection]) -> Result<String, Misplaced> {
    // What is written at one byte is written there together, in the order it is given.
    let mut bytes: BTreeMap<u64, (Position, String)> = BTreeMap::new();
    for injection in injections {
        match injection.position {
            Position::Brace(offset) | Position::After(offset) | Position::Block(offset) => bytes
                .entry(offset)
                .or_insert_with(|| (injection.position, String::new()))
                .1
                .push_str(&injection.source),
            Position::End | Position::IslandValuesModule | Position::IslandValues => {}
        }
    }
    // From the last to the first, so that an offset is still where it was when it is used.
    for (offset, (position, source)) in bytes.into_iter().rev() {
        let misplaced = match position {
            Position::After(_) | Position::Block(_) => Misplaced::After { offset },
            Position::Brace(_)
            | Position::End
            | Position::IslandValuesModule
            | Position::IslandValues => Misplaced::Brace { offset },
        };
        let Some(rest) = usize::try_from(offset)
            .ok()
            .and_then(|index| text.get(index..))
        else {
            return Err(misplaced);
        };
        let placed = match position {
            Position::After(_) | Position::Block(_) => {
                let line = rest.lines().next().unwrap_or_default().trim_start();
                line.is_empty() || line.starts_with("//")
            }
            Position::Brace(_)
            | Position::End
            | Position::IslandValuesModule
            | Position::IslandValues => rest.starts_with('}'),
        };
        if !placed {
            return Err(misplaced);
        }
        let index = text.len().saturating_sub(rest.len());
        text.insert_str(index, &source);
    }
    let inside: String = injections
        .iter()
        .filter(|injection| injection.position == Position::IslandValues)
        .map(|injection| injection.source.as_str())
        .collect();
    let mut placed_inside = inside.is_empty();
    for injection in injections {
        let source = match injection.position {
            Position::End => injection.source.clone(),
            // What is written inside the module goes before the brace it ends with.
            Position::IslandValuesModule => {
                let mut module = injection.source.clone();
                let brace = module.rfind('}').ok_or(Misplaced::IslandValues)?;
                module.insert_str(brace, &inside);
                placed_inside = true;
                module
            }
            Position::Brace(_)
            | Position::After(_)
            | Position::Block(_)
            | Position::IslandValues => continue,
        };
        // The file may end in a comment with no line break after it.
        text.push('\n');
        text.push_str(&source);
        text.push('\n');
    }
    if !placed_inside {
        return Err(Misplaced::IslandValues);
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
    /// The lengths of the tuples those hold that are longer than the codec's own.
    pub tuples: BTreeSet<usize>,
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
    /// The unstable features of the standard library the code written into the crate uses.
    pub features: Vec<String>,
    pub target: IslandTarget,
    /// Whether anything set aside runs threads, which every crate the island holds then shares.
    pub threads: bool,
    /// The widest atomic of the target the crate was analysed for.
    pub atomic_width: u64,
    /// How that target's hash tables read their control bytes.
    pub table_group: TableGroup,
    /// The numbers that target gives the names of its C library.
    pub numbering: Numbering,
    pub overflow_checks: bool,
    pub debug_assertions: bool,
    pub panics: Panics,
    pub exports: Vec<String>,
    /// The source file of the crate's root module.
    pub root: PathBuf,
    pub injections: Vec<Injection>,
    /// The lengths of the tuples that cross that are longer than the codec's own.
    pub tuples: BTreeSet<usize>,
    /// The structs and enums whose codecs are written into the crate.
    pub records: Vec<(SymbolId, Record)>,
    /// Those of them that cross as the payload of an `io::Error`, by rustc's identity of each.
    pub payloads: Vec<(SymbolId, TypeIdentity)>,
    /// What is written into linked crates.
    pub hosted: Vec<Hosted>,
    pub layouts: Vec<LayoutFact>,
    pub foreign: Vec<ForeignImport>,
    /// How many functions of each signature the crate's code may hand the island as pointers.
    pub trampolines: BTreeMap<String, u64>,
    /// The build with only the exports that let go of values the island holds.
    pub releasing: Releasing,
}

/// The exports that let go of values an island holds, and what they stand on, which the island
/// is built with where the program's code drops such values but reaches no island function of
/// the crate: those functions are left out, as the source they were read from may be another
/// target's than the island's.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Releasing {
    pub injections: Vec<Injection>,
}

/// Which of a crate's exports its island is built with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Built {
    /// Every export: the program reaches the crate's island functions.
    Whole,
    /// Only those that let go of values the island holds, which the program's code drops.
    Releasing,
}

impl IslandBuild {
    /// The manifest of the crate `crate_name`, told from others by `identity`, whose island goes to `artifact` and whose
    /// generated code is the files of `output`, built with the exports `built` says.
    pub fn manifest(
        self,
        (crate_name, identity): (String, String),
        unit: Unit,
        (artifact, output): (PathBuf, Vec<PathBuf>),
        built: Built,
    ) -> Manifest {
        let (exports, injections, records, hosted, tuples) = match built {
            Built::Whole => (
                self.exports,
                self.injections,
                self.records,
                self.hosted,
                self.tuples,
            ),
            Built::Releasing => (
                // The island need not have one: the program holds no value of a type that is not
                // compiled for the island's target, so it lets go of none.
                Vec::new(),
                self.releasing.injections,
                Vec::new(),
                Vec::new(),
                BTreeSet::new(),
            ),
        };
        Manifest {
            features: self.features,
            crate_name,
            identity,
            unit,
            target: self.target,
            threads: self.threads,
            atomic_width: self.atomic_width,
            table_group: self.table_group,
            numbering: self.numbering,
            overflow_checks: self.overflow_checks,
            debug_assertions: self.debug_assertions,
            panics: self.panics,
            artifact,
            exports,
            root: self.root,
            injections,
            tuples,
            records,
            hosted,
            layouts: self.layouts,
            foreign: self.foreign,
            trampolines: self.trampolines,
            output,
        }
    }
}

/// The build of one crate's island.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The unstable features of the standard library the code written into the crate uses,
    /// which the island compiles it with.
    pub features: Vec<String>,
    pub crate_name: String,
    /// What tells the crate from every other of the program, which its exports are named by.
    pub identity: String,
    pub unit: Unit,
    pub target: IslandTarget,
    /// Whether anything set aside runs threads.
    pub threads: bool,
    /// The widest atomic of the target the crate was analysed for, in bits: the island answers
    /// `target_has_atomic` as that target does, or it is another program.
    pub atomic_width: u64,
    /// How that target's hash tables read their control bytes: the island's read theirs so, or
    /// a map it holds grows and iterates as no map of the program would.
    pub table_group: TableGroup,
    /// The numbers that target gives the names of its C library: the island's code reads them, or
    /// an error, a flag or a family it hands the program is another's.
    pub numbering: Numbering,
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
    /// The lengths of the tuples that cross that are longer than the codec's own.
    pub tuples: BTreeSet<usize>,
    /// The structs and enums whose codecs are written into the crate, its own and those of the
    /// crates that write into it.
    pub records: Vec<(SymbolId, Record)>,
    /// What the crate's island writes into linked crates.
    pub hosted: Vec<Hosted>,
    /// The layout of every type the crate asks the layout of, as it was analysed.
    pub layouts: Vec<LayoutFact>,
    /// What the crate declares in `extern` blocks.
    pub foreign: Vec<ForeignImport>,
    /// How many functions of each signature, by its key, the crate's code may hand the island as
    /// pointers: the island holds as many trampolines of each as its crates' together.
    pub trampolines: BTreeMap<String, u64>,
    /// Every file generated for the crate, relative to the output directory: none is left
    /// when the island cannot be built, since none of the crate could run without it.
    pub output: Vec<PathBuf>,
}

impl Manifest {
    /// The file the manifest is kept in.
    pub fn file_name(&self) -> String {
        format!("{}.json", unit_name(self.unit, &self.crate_name))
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
mod tests;

//! The runtime's recasting witness of `Iterator`, `RecastingIterator`: generic at the witness
//! handed and at a recaster of its iterator and of its items, each requirement of
//! `IteratorWitness` and of `IteratorProvidedWitness` calls the handed witness's, so an impl's own
//! of a provided method is still called, each value it is handed made back and each it gives made,
//! and each witness it is handed whose clauses name the iterator or its items handed as the
//! recasting witness of it the other way: the handed witness itself where it is the iterator's
//! own, and an adapter of the iterator's `DoubleEndedIterator` or `ExactSizeIterator` that reads
//! it at the handed witness's iterator (`RecastingIterables.swift`).

use std::path::Path;

use super::super::PROTOCOLS as ITERATOR_PROTOCOLS;
use super::super::parse::{Requirement, declarations, parse, protocol_body};
use super::protocols::Protocol;
use super::{HANDED, Reading, forward_reading, recaster, recasting_of};

/// Where the recasting witness of `Iterator` is written, below the repository's root.
pub(in super::super) const ITERATOR_OUTPUT: &str =
    "mirror/swift/Sources/RydshiftMirror/lang/erased/RecastingIterators.swift";

/// The associated types of the recasting witness, which its recasters make of the handed one's.
const VALUES: [&str; 2] = ["Value", "Item"];

/// A witness a requirement is handed whose clauses name the iterator or its items: its generic
/// parameter, what the forward hands for it, and what the requirement's types name of it as the
/// handed witness's requirement names them.
struct Adapted {
    generic: String,
    handed: String,
    renamed: Vec<(String, String)>,
}

/// The associated type of the recasting witness that `right`, what a clause fixes a member at,
/// is: `Value` or `Item`, or a member of a witness adapted before that is one of them.
fn own_value(right: &str, adapted: &[Adapted]) -> Option<String> {
    if VALUES.contains(&right) {
        return Some(right.to_owned());
    }
    adapted
        .iter()
        .flat_map(|adapter| &adapter.renamed)
        .find(|(from, _)| from == right)
        .and_then(|(_, to)| to.strip_prefix(&format!("{HANDED}.")))
        .map(str::to_owned)
}

/// The witness `requirement` is handed for `generic`, bound by `conforms`, where a clause names
/// the iterator or its items: `adapted` holds those decided so far.
fn adapted_witness(
    requirement: &Requirement,
    (generic, conforms): (&str, &str),
    adapted: &[Adapted],
    protocols: &[Protocol],
) -> Result<Option<Adapted>, String> {
    let fixes: Vec<(&str, &str)> = requirement
        .clauses
        .iter()
        .filter_map(|clause| {
            let (left, right) = clause.split_once(" == ")?;
            let member = left.strip_prefix(generic)?.strip_prefix('.')?;
            Some((member, right))
        })
        .collect();
    let at = |member: &str| {
        fixes
            .iter()
            .find(|(name, _)| *name == member)
            .map(|(_, right)| *right)
    };
    let own = |member: &str| at(member).and_then(|right| own_value(right, adapted));
    let renamed: Vec<(String, String)> = fixes
        .iter()
        .filter_map(|(member, right)| {
            own_value(right, adapted)
                .map(|value| (format!("{generic}.{member}"), format!("{HANDED}.{value}")))
        })
        .collect();
    let iterator = || {
        at("Bound0").is_some_and(|bound| {
            adapted
                .iter()
                .any(|known| known.generic == bound && known.handed == HANDED)
        })
    };
    let handed = match conforms {
        "IteratorWitness"
            if own("Value").as_deref() == Some("Value")
                && own("Item").as_deref() == Some("Item") =>
        {
            HANDED.to_owned()
        }
        "DoubleEndedIteratorWitness" | "ExactSizeIteratorWitness"
            if own("Value").as_deref() == Some("Value") && iterator() =>
        {
            let adapter = conforms.trim_end_matches("IteratorWitness");
            format!(
                "Recasting{adapter}Items<{generic}, {HANDED}, {}, {}>",
                recaster("Value"),
                recaster("Item")
            )
        }
        _ if renamed.is_empty() => return Ok(None),
        "DropGlue" => {
            let value = own("Value").ok_or_else(|| format!("glue `{generic}`"))?;
            format!(
                "RecastGlueThrough<{generic}, InverseRecaster<{}>>",
                recaster(&value)
            )
        }
        _ => recasting_of(
            conforms,
            generic,
            &|member| own(member).map(|value| format!("InverseRecaster<{}>", recaster(&value))),
            protocols,
        )?,
    };
    Ok(Some(Adapted {
        generic: generic.to_owned(),
        handed,
        renamed,
    }))
}

/// The forward of `requirement`, a requirement of `IteratorWitness` or `IteratorProvidedWitness`.
fn forward(requirement: &Requirement, protocols: &[Protocol]) -> Result<String, String> {
    let fail = |what: String| format!("{what} of `{}` of `IteratorWitness`", requirement.name);
    // A witness of `Iterator`, which may be the iterator's own, is decided before one that names
    // it, and the rest in their order, each after a witness whose members its clauses name.
    let mut adapted: Vec<Adapted> = Vec::new();
    for iterators in [true, false] {
        for (generic, conforms) in &requirement.generics {
            let Some(conforms) = conforms else {
                continue;
            };
            if (conforms == "IteratorWitness") != iterators {
                continue;
            }
            if let Some(found) =
                adapted_witness(requirement, (generic, conforms), &adapted, protocols)
                    .map_err(fail)?
            {
                adapted.push(found);
            }
        }
    }
    let values: Vec<String> = VALUES.iter().map(|value| (*value).to_owned()).collect();
    forward_reading(
        requirement,
        &Reading {
            protocol: "IteratorWitness",
            values: &values,
            members: Vec::new(),
            adapted: adapted
                .iter()
                .map(|adapter| {
                    (
                        format!("{}.Type", adapter.generic),
                        format!("{}.self", adapter.handed),
                    )
                })
                .collect(),
            renamed: adapted
                .iter()
                .flat_map(|adapter| adapter.renamed.iter().cloned())
                .collect(),
        },
    )
}

/// The recasting witness of `Iterator`, from the runtime's protocols below `root`, each witness
/// its requirements are handed of another of `protocols` made by that one's.
pub(super) fn generate(root: &Path, protocols: &[Protocol]) -> Result<String, String> {
    let mut written = HEADER.to_owned();
    for (file, opening) in ITERATOR_PROTOCOLS {
        let source = std::fs::read_to_string(root.join(file))
            .map_err(|error| format!("cannot read {file}: {error}"))?;
        for declaration in declarations(protocol_body(&source, opening)?) {
            written.push('\n');
            written.push_str(&forward(&parse(&declaration)?, protocols)?);
        }
    }
    written.push_str("}\n");
    Ok(written)
}

/// What the file opens with.
const HEADER: &str = "\
// Generated by `pixi run generate:erased-iterators` from `iter/IteratorWitness.swift` and
// `iter/Provided.swift`, by `tooling/cli/src/erased_forwards/recasting/iterator.rs`. Do not edit.

/// `Handed`'s `Iterator`, of an iterator and items held as other types, each made by its recaster
/// (`Recasters.swift`). Each requirement calls `Handed`'s, so an impl's own of a provided method
/// is called, each value it is handed made back and each it gives made, a place read out and
/// written back as the call ends however it ends, or a view of it where what it gives holds its
/// borrow, and each witness it is handed whose clauses name the iterator or its items handed as
/// the recasting witness of it the other way: `Handed` where it is the iterator's own, and one of
/// the iterator's `DoubleEndedIterator` or `ExactSizeIterator` read at `Handed`'s iterator
/// (`RecastingIterables.swift`).
public enum RecastingIterator<Handed: IteratorWitness, ValueRecaster: Recaster, ItemRecaster: Recaster>: IteratorWitness
where ValueRecaster.Held == Handed.Value, ItemRecaster.Held == Handed.Item {
    public typealias Value = ValueRecaster.Target
    public typealias Item = ItemRecaster.Target
";

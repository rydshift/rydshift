//! The runtime's `Iterator` of another's items read as another type, `RecastItems`, each of whose
//! requirements calls the iterator's own: each item it gives read as the enum's, each it is
//! handed read back, a closure called through one of the other's items and an iterator it gives
//! crossed (`types.rs`), and each witness it is handed that names the items read at the
//! iterator's.

use super::parse::Requirement;
use super::types::{Fresh, Ty, converted};

/// The parameter of the enum that is the iterator whose items it reads as another type.
const SOURCE: &str = "Source";

/// What the forward hands the iterator's requirement for a witness it is handed, and the members
/// of that witness the iterator's requirement reads as another type, each by what it reads.
struct Adapted {
    generic: String,
    handed: String,
    renamed: Vec<(String, String)>,
}

/// What each clause of `requirement` fixes of `generic`, by the member's name.
fn fixed<'requirement>(
    requirement: &'requirement Requirement,
    generic: &str,
) -> Vec<(&'requirement str, &'requirement str)> {
    requirement
        .clauses
        .iter()
        .filter_map(|clause| {
            let (left, right) = clause.split_once(" == ")?;
            let member = left.strip_prefix(generic)?.strip_prefix('.')?;
            Some((member, right))
        })
        .collect()
}

/// The witness the iterator's requirement is handed for `generic`, bound by `conforms`, where a
/// clause names the items: `adapted` holds those decided so far.
fn adapted_witness(
    requirement: &Requirement,
    generic: &str,
    conforms: &str,
    adapted: &[Adapted],
) -> Result<Option<Adapted>, String> {
    let item = format!("{SOURCE}.Item");
    let fixes = fixed(requirement, generic);
    let at = |member: &str| {
        fixes
            .iter()
            .find(|(name, _)| *name == member)
            .map(|(_, right)| *right)
    };
    let of_items = |member: &str| at(member) == Some("Item");
    let read = |member: &str| {
        if of_items(member) {
            item.clone()
        } else {
            format!("{generic}.{member}")
        }
    };
    let made = |handed: String, renamed: Vec<(String, String)>| {
        Some(Adapted {
            generic: generic.to_owned(),
            handed,
            renamed,
        })
    };
    let item_renamed = vec![(format!("{generic}.Item"), item.clone())];
    Ok(match conforms {
        "IteratorWitness" if of_items("Item") && at("Value") == Some("Value") => {
            made(SOURCE.to_owned(), item_renamed)
        }
        "IntoIteratorWitness" if of_items("Item") => made(
            format!("RecastIntoIteratorItems<{generic}, {item}>"),
            item_renamed,
        ),
        "IntoIteratorWitness" if of_items("Value") => {
            made(format!("HandedIntoIterator<{generic}, {item}>"), Vec::new())
        }
        "CloneWitness" if of_items("Value") => {
            made(format!("RecastClone<{generic}, {item}>"), Vec::new())
        }
        "CopyWitness" if of_items("Value") => {
            made(format!("HandedCopy<{generic}, {item}>"), Vec::new())
        }
        "OrdWitness" if of_items("Value") => {
            made(format!("HandedOrd<{generic}, {item}>"), Vec::new())
        }
        "TryWitness" if of_items("Value") => {
            made(format!("HandedTry<{generic}, {item}>"), Vec::new())
        }
        "PartialOrdWitness" | "PartialEqWitness" if of_items("Value") || of_items("Other") => {
            let name = conforms.trim_end_matches("Witness");
            made(
                format!(
                    "Handed{name}<{generic}, {}, {}>",
                    read("Value"),
                    read("Other")
                ),
                Vec::new(),
            )
        }
        "FromIteratorWitness" | "ExtendWitness" | "SumWitness" | "ProductWitness"
            if of_items("Item") =>
        {
            let name = conforms.trim_end_matches("Witness");
            made(format!("Recast{name}<{generic}, {item}>"), Vec::new())
        }
        "DoubleEndedIteratorWitness" | "ExactSizeIteratorWitness"
            if at("Bound0").is_some_and(|bound| {
                adapted
                    .iter()
                    .any(|known| known.generic == bound && known.handed == SOURCE)
            }) =>
        {
            let adapter = match conforms {
                "DoubleEndedIteratorWitness" => "RecastDoubleEndedItems",
                _ => "RecastExactSize",
            };
            made(format!("{adapter}<{generic}, {SOURCE}>"), Vec::new())
        }
        _ if fixes.iter().any(|(_, right)| *right == "Item") => {
            return Err(format!(
                "no witness of `{conforms}` read at the iterator's items for `{generic}` of `{}`",
                requirement.name
            ));
        }
        _ => None,
    })
}

/// The forward of `requirement`.
pub(super) fn forward(requirement: &Requirement) -> Result<String, String> {
    let fail = |what: String| format!("{what} of `{}`", requirement.name);
    // A witness of the iterator itself is decided before one that names it.
    let mut adapted: Vec<Adapted> = Vec::new();
    for _ in 0..2 {
        for (generic, conforms) in &requirement.generics {
            let Some(conforms) = conforms else {
                continue;
            };
            if adapted.iter().any(|known| known.generic == *generic) {
                continue;
            }
            if let Some(found) = adapted_witness(requirement, generic, conforms, &adapted)? {
                adapted.push(found);
            }
        }
    }
    // A type as the iterator's requirement writes it.
    let item = format!("{SOURCE}.Item");
    let renamed = |name: &str| {
        if name == "Item" {
            return Some(item.clone());
        }
        adapted
            .iter()
            .flat_map(|adapter| &adapter.renamed)
            .find(|(from, _)| from == name)
            .map(|(_, to)| to.clone())
    };
    let mut fresh = Fresh::new();
    let mut arguments = Vec::new();
    for param in &requirement.params {
        let handed = adapted
            .iter()
            .find(|adapter| param.ty == format!("{}.Type", adapter.generic));
        let value = if let Some(adapter) = handed {
            format!("{}.self", adapter.handed)
        } else {
            let declared = Ty::parse(&param.ty)?;
            converted(
                &param.name,
                &declared,
                &declared.renamed(&renamed),
                &mut fresh,
            )
            .map_err(fail)?
        };
        arguments.push(if param.label == "_" {
            value
        } else {
            format!("{}: {value}", param.label)
        });
    }
    let tried = if requirement.throws { "try " } else { "" };
    let effects = if requirement.throws {
        " throws(Panic)"
    } else {
        ""
    };
    let call = format!(
        "{tried}{SOURCE}.{}({})",
        requirement.name,
        arguments.join(", ")
    );
    let (body, output) = match requirement.output.as_deref() {
        Some(output) => {
            let declared = Ty::parse(output)?;
            let given = declared.renamed(&renamed);
            let body = if given == declared {
                call
            } else {
                let made = converted("given", &given, &declared, &mut fresh).map_err(fail)?;
                format!(
                    "let given: {} = {call}\n        return {made}",
                    given.text()
                )
            };
            (body, format!(" -> {output}"))
        }
        None => (call, String::new()),
    };
    let clauses = if requirement.clauses.is_empty() {
        String::new()
    } else {
        format!(" where {}", requirement.clauses.join(", "))
    };
    Ok(format!(
        "    public static func {}{}{}{effects}{output}{clauses} {{\n        {body}\n    }}\n",
        requirement.name, requirement.generics_text, requirement.params_text
    ))
}

/// What the enum's declaration opens with.
pub(super) const HEADER: &str = "\
// Generated by `pixi run generate:erased-iterators` from `iter/IteratorWitness.swift` and
// `iter/Provided.swift`, by `tooling/cli/src/erased_forwards/`. Do not edit.

/// `Source`'s `Iterator`, its items read as `Item`, which holds them as another type: what an
/// erased iterator whose bound leaves its items open forwards to, its items the `Any` that holds
/// the impl's (`ErasedIterators.swift`), and what a witness that takes in items reads an iterator
/// of the items it is handed as (`RecastWitnesses.swift`). Each requirement calls `Source`'s, each
/// item it gives read as `Item` and each it is handed read back, a closure called through one of
/// `Source`'s items and an iterator it gives crossed (`CrossedAdapters.swift`); a witness it is
/// handed of the items is read at `Source`'s, one of the iterator itself is `Source` or reads its
/// items so, and one of what takes in items takes in `Source`'s.
public enum RecastItems<Source: IteratorWitness, Item>: IteratorWitness {
    public typealias Value = Source.Value
";

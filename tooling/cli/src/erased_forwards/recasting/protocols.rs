//! The runtime's witness protocols a recasting witness is written of, read from their
//! declarations as they are: each one's associated types, the witnesses it names, its static
//! properties and its requirements, those of a protocol it refines first, which its own file or
//! another declares.

use std::path::Path;

use super::super::parse::{Requirement, declarations, parse, protocol_body, split_top};

/// Where the runtime's sources are, below the repository's root.
const SOURCES: &str = "mirror/swift/Sources/RydshiftMirror";

/// Each protocol a recasting witness is written of, by the file below `SOURCES` that declares it.
const PROTOCOLS: [(&str, &str); 61] = [
    ("lang/Witnesses.swift", "CloneWitness"),
    ("lang/Witnesses.swift", "CopyWitness"),
    ("hash/Hasher.swift", "HashWitness"),
    ("lang/Witnesses.swift", "DefaultWitness"),
    ("convert/ToString.swift", "ToStringWitness"),
    ("lang/Witnesses.swift", "DebugWitness"),
    ("lang/Witnesses.swift", "DisplayWitness"),
    ("lang/Witnesses.swift", "OctalWitness"),
    ("lang/Witnesses.swift", "LowerHexWitness"),
    ("lang/Witnesses.swift", "UpperHexWitness"),
    ("lang/Witnesses.swift", "BinaryWitness"),
    ("lang/Witnesses.swift", "LowerExpWitness"),
    ("lang/Witnesses.swift", "UpperExpWitness"),
    ("lang/Witnesses.swift", "PointerWitness"),
    ("lang/Witnesses.swift", "PartialEqWitness"),
    ("lang/Witnesses.swift", "PartialOrdWitness"),
    ("lang/Witnesses.swift", "OrdWitness"),
    ("ops/Operators.swift", "AddWitness"),
    ("ops/Operators.swift", "SubWitness"),
    ("ops/Operators.swift", "MulWitness"),
    ("ops/Operators.swift", "DivWitness"),
    ("ops/Operators.swift", "RemWitness"),
    ("ops/Operators.swift", "BitAndWitness"),
    ("ops/Operators.swift", "BitOrWitness"),
    ("ops/Operators.swift", "BitXorWitness"),
    ("ops/Operators.swift", "ShlWitness"),
    ("ops/Operators.swift", "ShrWitness"),
    ("ops/Assignments.swift", "AddAssignWitness"),
    ("ops/Assignments.swift", "SubAssignWitness"),
    ("ops/Assignments.swift", "MulAssignWitness"),
    ("ops/Assignments.swift", "DivAssignWitness"),
    ("ops/Assignments.swift", "RemAssignWitness"),
    ("ops/Assignments.swift", "BitAndAssignWitness"),
    ("ops/Assignments.swift", "BitOrAssignWitness"),
    ("ops/Assignments.swift", "BitXorAssignWitness"),
    ("ops/Assignments.swift", "ShlAssignWitness"),
    ("ops/Assignments.swift", "ShrAssignWitness"),
    ("ops/Operators.swift", "NegWitness"),
    ("ops/Operators.swift", "NotWitness"),
    ("convert/Conversions.swift", "FromWitness"),
    ("convert/Conversions.swift", "IntoWitness"),
    ("convert/Fallible.swift", "TryFromWitness"),
    ("convert/Fallible.swift", "TryIntoWitness"),
    ("convert/Conversions.swift", "FromStrWitness"),
    ("borrow/Views.swift", "AsRefWitness"),
    ("borrow/Views.swift", "DerefWitness"),
    ("borrow/Views.swift", "BorrowWitness"),
    ("borrow/Views.swift", "AsMutWitness"),
    ("borrow/Views.swift", "BorrowMutWitness"),
    ("borrow/DerefMut.swift", "DerefMutWitness"),
    ("ops/Index.swift", "IndexWitness"),
    ("ops/Index.swift", "IndexMutWitness"),
    ("error/Error.swift", "ErrorWitness"),
    ("result/TryWitnesses.swift", "TryWitness"),
    ("iter/Iterables.swift", "IntoIteratorWitness"),
    ("iter/Accumulations.swift", "FromIteratorWitness"),
    ("iter/Extended.swift", "ExtendWitness"),
    ("iter/Accumulations.swift", "SumWitness"),
    ("iter/Accumulations.swift", "ProductWitness"),
    (
        "iter/DoubleEndedWitness.swift",
        "DoubleEndedIteratorWitness",
    ),
    ("iter/Exact.swift", "ExactSizeIteratorWitness"),
];

/// Each protocol a protocol of `PROTOCOLS` refines that another file declares than its own, by
/// that file below `SOURCES`.
const REFINED: [(&str, &str); 2] = [
    ("iter/Provided.swift", "DoubleEndedProvidedWitness"),
    ("iter/Provided.swift", "ExactSizeProvidedWitness"),
];

/// The associated types of `IteratorWitness`, which a witness of the iterator traits other than
/// `Iterator` names its impl of as a member.
const ITERATOR_VALUES: [&str; 2] = ["Value", "Item"];

/// A witness protocol as its declaration reads: its associated types that are values, the
/// witnesses of supertraits it names, its static properties by name and type, and its
/// requirements. `held` is each associated type of a member's that no clause fixes and that a
/// recasting witness makes by a recaster of its own, by its path from the protocol: the items of
/// the impl of `Iterator` an iterator trait names, `Bound0.Item`.
pub(super) struct Protocol {
    pub(super) name: String,
    pub(super) values: Vec<String>,
    pub(super) held: Vec<String>,
    pub(super) members: Vec<Member>,
    pub(super) properties: Vec<(String, String)>,
    pub(super) requirements: Vec<Requirement>,
}

/// An associated type of a protocol that is a witness of another: its name, the protocol, and
/// what the protocol's clauses fix of it, each associated type of it by name with what fixes it.
pub(super) struct Member {
    pub(super) name: String,
    pub(super) conforms: String,
    pub(super) fixed: Vec<(String, String)>,
}

impl Protocol {
    /// The trait the protocol is the witness of.
    pub(super) fn trait_name(&self) -> &str {
        self.name.strip_suffix("Witness").unwrap_or(&self.name)
    }
}

/// The line of `text` that opens the declaration of the protocol `name`.
fn opening<'text>(text: &'text str, name: &str) -> Result<&'text str, String> {
    let declared = format!("public protocol {name}");
    text.lines()
        .find(|line| {
            line.strip_prefix(&declared)
                .is_some_and(|rest| rest.starts_with([' ', '<', ':']))
        })
        .ok_or_else(|| format!("no declaration of `{name}`"))
}

/// Each line of `body`, a clause that goes on from the line before it joined to that line.
fn joined(body: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in body.lines().map(str::trim) {
        match lines.last_mut() {
            Some(last) if line.starts_with("where ") => {
                last.push(' ');
                last.push_str(line);
            }
            Some(_) | None => lines.push(line.to_owned()),
        }
    }
    lines
}

/// The protocols `opening`, the line that declares one, says it refines.
fn refined(opening: &str) -> Vec<String> {
    let declared = opening.trim_end().trim_end_matches('{');
    let Some((_, refined)) = declared.split_once(':') else {
        return Vec::new();
    };
    refined
        .split(',')
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

/// The text of the runtime's file below `SOURCES` at `file`.
fn source(root: &Path, file: &str) -> Result<String, String> {
    let path = root.join(SOURCES).join(file);
    std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// The protocol `name`, read from `text`, after what each protocol it refines declares, which
/// `text` declares or a file of `REFINED` below `root` does. An associated type a refined
/// protocol declares and the protocol declares again is read once.
fn read_protocol(root: &Path, text: &str, name: &str) -> Result<Protocol, String> {
    let opened = opening(text, name)?;
    let body = protocol_body(text, opened)?;
    let mut read = Protocol {
        name: name.to_owned(),
        values: Vec::new(),
        held: Vec::new(),
        members: Vec::new(),
        properties: Vec::new(),
        requirements: Vec::new(),
    };
    for refined in refined(opened) {
        let inherited = if opening(text, &refined).is_ok() {
            read_protocol(root, text, &refined)?
        } else {
            let (file, _) = REFINED
                .iter()
                .find(|(_, declared)| *declared == refined)
                .ok_or_else(|| {
                    format!(
                        "`{name}` refines `{refined}`, which no file the generator reads declares"
                    )
                })?;
            read_protocol(root, &source(root, file)?, &refined)?
        };
        read.values.extend(inherited.values);
        read.members.extend(inherited.members);
        read.properties.extend(inherited.properties);
        read.requirements.extend(inherited.requirements);
    }
    for line in joined(body) {
        let line = line.as_str();
        if let Some(declared) = line.strip_prefix("associatedtype ") {
            let Some((member, conforms)) = declared.split_once(':') else {
                let value = declared.trim();
                if !read.values.iter().any(|known| known == value) {
                    read.values.push(value.to_owned());
                }
                continue;
            };
            let (conforms, clauses) = conforms.split_once(" where ").unwrap_or((conforms, ""));
            // A default an impl may leave it at is no part of what it conforms to.
            let conforms = conforms
                .split_once(" = ")
                .map_or(conforms, |(conforms, _)| conforms);
            let mut fixed = Vec::new();
            for clause in split_top(clauses) {
                let (left, right) = clause
                    .split_once(" == ")
                    .ok_or_else(|| format!("a clause `{clause}` of `{name}`"))?;
                let of = left
                    .strip_prefix(member.trim())
                    .and_then(|rest| rest.strip_prefix('.'))
                    .ok_or_else(|| format!("a clause `{clause}` of `{name}`"))?;
                fixed.push((of.to_owned(), right.to_owned()));
            }
            read.members.retain(|known| known.name != member.trim());
            read.members.push(Member {
                name: member.trim().to_owned(),
                conforms: conforms.trim().to_owned(),
                fixed,
            });
        } else if let Some(declared) = line.strip_prefix("static var ") {
            let (property, ty) = declared
                .strip_suffix("{ get }")
                .and_then(|declared| declared.split_once(':'))
                .ok_or_else(|| format!("a property `{line}` of `{name}`"))?;
            read.properties
                .push((property.trim().to_owned(), ty.trim().to_owned()));
        }
    }
    for declaration in declarations(body) {
        read.requirements.push(parse(&declaration)?);
    }
    read.held = read
        .members
        .iter()
        .filter(|member| member.conforms == "IteratorWitness")
        .flat_map(|member| {
            ITERATOR_VALUES
                .iter()
                .filter(|value| !member.fixed.iter().any(|(fixed, _)| fixed == *value))
                .map(|value| format!("{}.{value}", member.name))
        })
        .collect();
    Ok(read)
}

/// Each protocol of `PROTOCOLS`, read from the runtime's sources below `root`.
pub(super) fn read_protocols(root: &Path) -> Result<Vec<Protocol>, String> {
    let mut protocols = Vec::new();
    for (file, name) in PROTOCOLS {
        protocols.push(read_protocol(root, &source(root, file)?, name)?);
    }
    Ok(protocols)
}

//! The runtime's recasting witnesses, `Recasting<Trait>`, one beside each `<Trait>Witness` of a
//! trait of the standard library's an erased witness forwards, `Iterator`'s written of its own
//! protocols (`iterator.rs`): an enum generic at a witness, `Handed`, and at a recaster of each
//! associated type of it (`Recasters.swift`), whose associated types are what those make. Each requirement calls
//! `Handed`'s, each value it is handed made back as `Handed` takes it and each it gives made by
//! the recaster, a witness it is handed whose where-clause names the associated types handed as
//! the recasting witness of it the other way, and each witness of a supertrait the protocol names
//! is the recasting witness of `Handed`'s, the items of the impl of `Iterator` an iterator trait
//! names made by a recaster of their own. A place handed to a requirement that gives what may
//! hold the place's borrow, a `&mut` or what a view trait lends, is a view of it, whose objects
//! of the runtime's are views of the place's, and what the requirement gives is made so too
//! (`Placing.swift`).

mod iterator;
mod protocols;

use std::path::Path;

use super::parse::Requirement;
use super::types::{Fresh, Ty, closure, converted};
use protocols::{Protocol, read_protocols};

pub(super) use iterator::ITERATOR_OUTPUT;

/// Where the recasting witnesses are written, below the repository's root.
pub(super) const OUTPUT: &str =
    "mirror/swift/Sources/RydshiftMirror/lang/erased/RecastingWitnesses.swift";

/// The generic parameter of a recasting witness that is the witness it is handed.
const HANDED: &str = "Handed";

/// The recaster parameter of a recasting witness of the associated type `name`, or of one a member
/// holds by its path, `Bound0.Item`, named by its own name.
fn recaster(name: &str) -> String {
    let own = name.rsplit('.').next().unwrap_or(name);
    format!("{own}Recaster")
}

/// A leaf of a requirement's type made between a recasting witness's associated type and
/// `Handed`'s: made back by the recaster toward `Handed`, and made by it away from it.
fn recast_leaf(value: &str, from: &Ty, to: &Ty) -> String {
    let named = |ty: &Ty| match ty {
        Ty::Named(name, _) => name.clone(),
        Ty::Tuple(_) | Ty::Function { .. } => String::new(),
    };
    let (from, to) = (named(from), named(to));
    match (to.strip_prefix("Handed."), from.strip_prefix("Handed.")) {
        (Some(own), _) => format!("{}.back({value})", recaster(own)),
        (None, Some(own)) => format!("{}.made({value})", recaster(own)),
        (None, None) => format!("({value} as! {to})"),
    }
}

/// `recast_leaf` of a value in a place both sides reach, each object of the runtime's in it made a
/// view of the other's.
fn placed_leaf(value: &str, from: &Ty, to: &Ty) -> String {
    let named = |ty: &Ty| match ty {
        Ty::Named(name, _) => name.clone(),
        Ty::Tuple(_) | Ty::Function { .. } => String::new(),
    };
    let (from, to) = (named(from), named(to));
    match (to.strip_prefix("Handed."), from.strip_prefix("Handed.")) {
        (Some(own), _) => format!("{}.placedBack({value})", recaster(own)),
        (None, Some(own)) => format!("{}.placed({value})", recaster(own)),
        (None, None) => format!("({value} as! {to})"),
    }
}

/// Whether a requirement's output, `output`, may hold the borrow of a place it is handed: a
/// `&mut`, or what a view trait lends.
fn holds_place(output: &str) -> bool {
    output.contains("MutRef")
        || output
            .split(|character: char| !character.is_alphanumeric())
            .any(|word| word == "Lent")
}

/// The recasting witness of `of`, a protocol of `protocols`, handed `witness` and making each
/// associated type of it `fixed` names by the recaster it gives, the rest as `witness` does.
fn recasting_of(
    of: &str,
    witness: &str,
    fixed: &dyn Fn(&str) -> Option<String>,
    protocols: &[Protocol],
) -> Result<String, String> {
    // `Iterator`'s is written of its own protocols, beside the others (`iterator.rs`).
    if of == "IteratorWitness" {
        let made = |value: &str| {
            fixed(value).unwrap_or_else(|| format!("SameRecaster<{witness}.{value}>"))
        };
        return Ok(format!(
            "RecastingIterator<{witness}, {}, {}>",
            made("Value"),
            made("Item")
        ));
    }
    let protocol = protocols
        .iter()
        .find(|protocol| protocol.name == of)
        .ok_or_else(|| format!("no recasting witness of `{of}`"))?;
    let mut arguments = vec![witness.to_owned()];
    for value in protocol.values.iter().chain(&protocol.held) {
        arguments.push(fixed(value).unwrap_or_else(|| format!("SameRecaster<{witness}.{value}>")));
    }
    Ok(format!(
        "Recasting{}<{}>",
        protocol.trait_name(),
        arguments.join(", ")
    ))
}

/// How a forward reads a requirement of `protocol`: each associated type of `values` as
/// `Handed`'s, each witness it is handed `adapted` names, by the type of the parameter that hands
/// it, as what the forward hands for it, and each type `renamed` names as `Handed`'s requirement
/// names it, where no parameter names one of `members`.
struct Reading<'reading> {
    protocol: &'reading str,
    values: &'reading [String],
    members: Vec<&'reading str>,
    adapted: Vec<(String, String)>,
    renamed: Vec<(String, String)>,
}

/// The forward of `requirement`, a requirement of `protocol`.
fn forward(
    protocol: &Protocol,
    requirement: &Requirement,
    protocols: &[Protocol],
) -> Result<String, String> {
    let fail = |what: String| format!("{what} of `{}` of `{}`", requirement.name, protocol.name);
    let values: Vec<String> = protocol
        .values
        .iter()
        .chain(&protocol.held)
        .cloned()
        .collect();
    let renamed = |name: &str| {
        values
            .iter()
            .any(|value| value == name)
            .then(|| format!("{HANDED}.{name}"))
    };
    // A witness the requirement is handed whose clauses fix it by the associated types is handed
    // as the recasting witness of it the other way.
    let mut adapted = Vec::new();
    for (generic, conforms) in &requirement.generics {
        let Some(conforms) = conforms else {
            continue;
        };
        let fixed: Vec<(&str, &str)> = requirement
            .clauses
            .iter()
            .filter_map(|clause| {
                let (left, right) = clause.split_once(" == ")?;
                let member = left.strip_prefix(generic.as_str())?.strip_prefix('.')?;
                renamed(right).map(|_| (member, right))
            })
            .collect();
        if fixed.is_empty() {
            continue;
        }
        let inverse = |member: &str| {
            fixed
                .iter()
                .find(|(name, _)| *name == member)
                .map(|(_, value)| format!("InverseRecaster<{}>", recaster(value)))
        };
        let handed = if conforms == "DropGlue" {
            let through = inverse("Value").ok_or_else(|| fail(format!("glue `{generic}`")))?;
            format!("RecastGlueThrough<{generic}, {through}>")
        } else {
            recasting_of(conforms, generic, &inverse, protocols).map_err(fail)?
        };
        adapted.push((format!("{generic}.Type"), format!("{handed}.self")));
    }
    forward_reading(
        requirement,
        &Reading {
            protocol: &protocol.name,
            values: &values,
            members: protocol
                .members
                .iter()
                .map(|member| member.name.as_str())
                .collect(),
            adapted,
            renamed: Vec::new(),
        },
    )
}

/// The forward of `requirement`, read as `reading` says.
fn forward_reading(requirement: &Requirement, reading: &Reading<'_>) -> Result<String, String> {
    let fail = |what: String| format!("{what} of `{}` of `{}`", requirement.name, reading.protocol);
    let renamed = |name: &str| {
        if reading.values.iter().any(|value| value == name) {
            return Some(format!("{HANDED}.{name}"));
        }
        reading
            .renamed
            .iter()
            .find(|(from, _)| from == name)
            .map(|(_, to)| to.clone())
    };
    let adapted = &reading.adapted;
    let mut fresh = Fresh::leaves(recast_leaf);
    let mut prelude = Vec::new();
    // Each place read out as `Handed` takes it, by what it is lent as and the call that lends it.
    let mut lent = Vec::new();
    // Whether a place is handed as a view of it, whose borrow what the requirement gives holds.
    let mut viewed = false;
    let mut arguments = Vec::new();
    for param in &requirement.params {
        // A member's type held as a value of the witness's own, as `Bound0.Item`, names no member.
        let unheld = reading
            .values
            .iter()
            .filter(|value| value.contains('.'))
            .fold(param.ty.clone(), |ty, value| ty.replace(value.as_str(), ""));
        if reading.members.iter().any(|member| unheld.contains(member)) {
            return Err(fail(format!("a parameter of `{}`", param.ty)));
        }
        let value = if let Some((_, handed)) = adapted.iter().find(|(ty, _)| *ty == param.ty) {
            handed.clone()
        } else {
            let declared = Ty::parse(&param.ty)?;
            let theirs = declared.renamed(&renamed);
            if let (Ty::Named(place, ours), Ty::Named(_, held)) = (&declared, &theirs)
                && place == "MutRef"
                && declared != theirs
                && let ([ours], [held]) = (ours.as_slice(), held.as_slice())
            {
                // A place whose borrow what the requirement gives may hold is a view of it: each
                // read a value in the place, whose objects are views of the place's, and each
                // write made back.
                if requirement.output.as_deref().is_some_and(holds_place) {
                    let toward = fresh.with_leaf(placed_leaf, |fresh| closure(ours, held, fresh));
                    let back = closure(held, ours, &mut fresh).map_err(fail)?;
                    viewed = true;
                    arguments.push(format!(
                        "{}{}.crossed({}, {back})",
                        if param.label == "_" {
                            String::new()
                        } else {
                            format!("{}: ", param.label)
                        },
                        param.name,
                        toward.map_err(fail)?
                    ));
                    continue;
                }
                // A place is read out and written back as the call ends, however it ends, so
                // what `Handed` changes in place is kept.
                if !requirement.throws {
                    return Err(fail(
                        "a place handed to a requirement that does not throw".to_owned(),
                    ));
                }
                let name = fresh.name("lent");
                let toward = closure(ours, held, &mut fresh).map_err(fail)?;
                let back = closure(held, ours, &mut fresh).map_err(fail)?;
                lent.push(format!(
                    "{}.lent({toward}, {back}) {{ ({name}: MutRef<{}>) throws(Panic) in ",
                    param.name,
                    held.text()
                ));
                name
            } else if param.ty.starts_with("inout ") && declared != theirs {
                let held = fresh.name("held");
                let toward =
                    converted(&param.name, &declared, &theirs, &mut fresh).map_err(fail)?;
                let back = converted(&held, &theirs, &declared, &mut fresh).map_err(fail)?;
                prelude.push(format!("var {held}: {} = {toward}", theirs.text()));
                prelude.push(format!("defer {{ {} = {back} }}", param.name));
                format!("&{held}")
            } else if param.ty.starts_with("inout ") {
                format!("&{}", param.name)
            } else {
                let made = converted(&param.name, &declared, &theirs, &mut fresh).map_err(fail)?;
                // A value made through a closure is made before the call, which Swift's compiler
                // lowers where a place's lending closure would hold it; a function handed is not
                // escaping, so it is made where it is handed.
                if made.contains('{') && !matches!(declared, Ty::Function { .. }) {
                    let name = fresh.name("handed");
                    prelude.push(format!("let {name}: {} = {made}", theirs.text()));
                    name
                } else {
                    made
                }
            }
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
    let mut call = format!(
        "{tried}{HANDED}.{}({})",
        requirement.name,
        arguments.join(", ")
    );
    for lending in lent.iter().rev() {
        call = format!("try {lending}{call} }}");
    }
    let (mut body, output) = match requirement.output.as_deref() {
        Some(output) => {
            let declared = Ty::parse(output)?;
            let given = declared.renamed(&renamed);
            let body = if given == declared {
                vec![format!("return {call}")]
            } else {
                let made = if viewed {
                    fresh.with_leaf(placed_leaf, |fresh| {
                        converted("given", &given, &declared, fresh)
                    })
                } else {
                    converted("given", &given, &declared, &mut fresh)
                }
                .map_err(fail)?;
                vec![
                    format!("let given: {} = {call}", given.text()),
                    format!("return {made}"),
                ]
            };
            (body, format!(" -> {output}"))
        }
        None => (vec![call], String::new()),
    };
    prelude.append(&mut body);
    let clauses = if requirement.clauses.is_empty() {
        String::new()
    } else {
        format!(" where {}", requirement.clauses.join(", "))
    };
    Ok(format!(
        "    public static func {}{}{}{effects}{output}{clauses} {{\n        {}\n    }}\n",
        requirement.name,
        requirement.generics_text,
        requirement.params_text,
        prelude.join("\n        ")
    ))
}

/// The recasting witness of `protocol`.
fn recasting(protocol: &Protocol, protocols: &[Protocol]) -> Result<String, String> {
    let name = &protocol.name;
    let mut generics = vec![format!("{HANDED}: {name}")];
    let mut clauses = Vec::new();
    let mut members = Vec::new();
    for value in protocol.values.iter().chain(&protocol.held) {
        let recaster = recaster(value);
        let generic = format!("{recaster}: Recaster");
        if generics.contains(&generic) {
            return Err(format!("two recasters `{recaster}` of `{name}`"));
        }
        generics.push(generic);
        clauses.push(format!("{recaster}.Held == {HANDED}.{value}"));
        // What a member holds is the member's, which its recasting witness makes.
        if !protocol.held.contains(value) {
            members.push(format!(
                "    public typealias {value} = {recaster}.Target\n"
            ));
        }
    }
    for member in &protocol.members {
        let fixed = |of: &str| {
            let held = format!("{}.{of}", member.name);
            member
                .fixed
                .iter()
                .find(|(name, right)| name == of && protocol.values.contains(right))
                .map(|(_, right)| recaster(right))
                .or_else(|| protocol.held.contains(&held).then(|| recaster(&held)))
        };
        let witness = format!("{HANDED}.{}", member.name);
        members.push(format!(
            "    public typealias {} = {}\n",
            member.name,
            recasting_of(&member.conforms, &witness, &fixed, protocols)?
        ));
    }
    for (property, ty) in &protocol.properties {
        members.push(format!(
            "\n    public static var {property}: {ty} {{ {HANDED}.{property} }}\n"
        ));
    }
    for requirement in &protocol.requirements {
        members.push(format!("\n{}", forward(protocol, requirement, protocols)?));
    }
    Ok(format!(
        "\n/// `{HANDED}`'s `{}`, of values it holds as other types, each made by its recaster.\npublic enum Recasting{}<{}>: {name}\nwhere {} {{\n{}}}\n",
        protocol.trait_name(),
        protocol.trait_name(),
        generics.join(", "),
        clauses.join(", "),
        members.concat()
    ))
}

/// The recasting witnesses, from the runtime's protocols below `root`.
/// The recasting witnesses, and the recasting witness of `Iterator` with the iterators it reads
/// the witnesses of the iterator itself through, from the runtime's protocols below `root`.
pub(super) fn generate(root: &Path) -> Result<(String, String), String> {
    let protocols = read_protocols(root)?;
    let mut written = HEADER.to_owned();
    for protocol in &protocols {
        written.push_str(&recasting(protocol, &protocols)?);
    }
    Ok((written, iterator::generate(root, &protocols)?))
}

/// What the file opens with.
const HEADER: &str = "\
// Generated by `pixi run generate:erased-iterators` from the runtime's witness protocols, by
// `tooling/cli/src/erased_forwards/recasting/`. Do not edit.

// The witnesses of values one side of a call holds as other types than the other side does, where
// Swift's cast does not make the one the other: each forwards to the witness it is handed, what it
// is handed made back by the recaster of its type and what it gives made by it
// (`Recasters.swift`), and the witness of each supertrait its protocol names is the recasting
// witness of the handed one's.
";

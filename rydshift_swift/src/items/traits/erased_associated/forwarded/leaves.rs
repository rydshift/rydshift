//! The leaves of a requirement's types that name a protocol's associated types: as the forwarding
//! enum declares them and as the opened impl's witness does.

use super::OPENED;
use crate::swift::Type as SwiftType;

/// `ty`, each of `names`, the associated types of a protocol, as `named` makes it.
pub(super) fn renamed_leaves(
    ty: &SwiftType,
    names: &[String],
    named: &impl Fn(&str) -> SwiftType,
) -> SwiftType {
    let each = |parts: &[SwiftType]| -> Vec<SwiftType> {
        parts
            .iter()
            .map(|part| renamed_leaves(part, names, named))
            .collect()
    };
    match ty {
        SwiftType::Named { path, arguments } => match path.as_slice() {
            [name] if arguments.is_empty() && names.contains(name) => named(name),
            _ => SwiftType::Named {
                path: path.clone(),
                arguments: each(arguments),
            },
        },
        SwiftType::Member {
            base,
            name,
            arguments,
        } if **base == SwiftType::Conforming && arguments.is_empty() && names.contains(name) => {
            named(name)
        }
        SwiftType::Member {
            base,
            name,
            arguments,
        } => SwiftType::Member {
            base: Box::new(renamed_leaves(base, names, named)),
            name: name.clone(),
            arguments: each(arguments),
        },
        SwiftType::Tuple(parts) => SwiftType::Tuple(each(parts)),
        SwiftType::Metatype(inner) => {
            SwiftType::Metatype(Box::new(renamed_leaves(inner, names, named)))
        }
        SwiftType::Existential(inner) => {
            SwiftType::Existential(Box::new(renamed_leaves(inner, names, named)))
        }
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params),
            throws: throws.clone(),
            output: Box::new(renamed_leaves(output, names, named)),
        },
        SwiftType::Opaque(parts) => SwiftType::Opaque(each(parts)),
        SwiftType::Conforming => SwiftType::Conforming,
        SwiftType::Any => SwiftType::Any,
    }
}

/// `ty`, each member of a witness the protocol names, `Self.PartBound0.Item`, the opened
/// witness's: a projection of an associated type through the witness of its bound.
pub(super) fn opened_members(ty: &SwiftType) -> SwiftType {
    let each =
        |parts: &[SwiftType]| -> Vec<SwiftType> { parts.iter().map(opened_members).collect() };
    match ty {
        SwiftType::Member {
            base,
            name,
            arguments,
        } => match chain(base) {
            Some(mut path) if arguments.is_empty() => {
                path.push(name.clone());
                SwiftType::named(OPENED, &path.iter().map(String::as_str).collect::<Vec<_>>())
            }
            Some(_) | None => SwiftType::Member {
                base: Box::new(opened_members(base)),
                name: name.clone(),
                arguments: each(arguments),
            },
        },
        SwiftType::Named { path, arguments } => SwiftType::Named {
            path: path.clone(),
            arguments: each(arguments),
        },
        SwiftType::Tuple(parts) => SwiftType::Tuple(each(parts)),
        SwiftType::Opaque(parts) => SwiftType::Opaque(each(parts)),
        SwiftType::Metatype(inner) => SwiftType::Metatype(Box::new(opened_members(inner))),
        SwiftType::Existential(inner) => SwiftType::Existential(Box::new(opened_members(inner))),
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params),
            throws: throws.clone(),
            output: Box::new(opened_members(output)),
        },
        SwiftType::Conforming => SwiftType::Conforming,
        SwiftType::Any => SwiftType::Any,
    }
}

/// The names of the members `ty` reaches from `Self`, where it is a chain of them.
fn chain(ty: &SwiftType) -> Option<Vec<String>> {
    match ty {
        SwiftType::Conforming => Some(Vec::new()),
        SwiftType::Member {
            base,
            name,
            arguments,
        } if arguments.is_empty() => {
            let mut path = chain(base)?;
            path.push(name.clone());
            Some(path)
        }
        SwiftType::Member { .. }
        | SwiftType::Named { .. }
        | SwiftType::Tuple(_)
        | SwiftType::Metatype(_)
        | SwiftType::Function { .. }
        | SwiftType::Existential(_)
        | SwiftType::Opaque(_)
        | SwiftType::Any => None,
    }
}

/// Whether `ty` is an associated type of the opened witness.
pub(super) fn opened(ty: &SwiftType) -> bool {
    matches!(ty, SwiftType::Named { path, .. } if path.first().is_some_and(|root| root == OPENED))
}

/// Whether the leaves `from` and `to` of a requirement's type are one an associated type of the
/// enum's and the other the opened witness's of the same, which Swift casts.
pub(super) fn opened_leaf(from: &SwiftType, to: &SwiftType) -> bool {
    opened(from) || opened(to)
}

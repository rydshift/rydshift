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

/// `ty`, where it is a member of a witness enum beside the forwarding one, `PartBound0.Item`,
/// what that enum declares it as, of `siblings`, each enum's name with its aliases.
pub(super) fn sibling_members(
    ty: &SwiftType,
    siblings: &[(String, Vec<(String, SwiftType)>)],
) -> SwiftType {
    if let SwiftType::Member {
        base,
        name,
        arguments,
    } = ty
        && let SwiftType::Named {
            path,
            arguments: held,
        } = base.as_ref()
        && arguments.is_empty()
        && held.is_empty()
        && let [sibling] = path.as_slice()
        && let Some((_, alias)) = siblings
            .iter()
            .find(|(known, _)| known == sibling)
            .and_then(|(_, aliases)| aliases.iter().find(|(alias, _)| alias == name))
    {
        return alias.clone();
    }
    ty.clone()
}

/// `ty`, where it is a member of a witness enum beside the forwarding one, `PartBound0.Item`, of
/// `siblings`, the opened impl's witness's of the same: a value of one the requirement takes or
/// gives itself, which Swift casts. One inside another type is the enum's on both sides.
pub(super) fn opened_siblings(ty: &SwiftType, siblings: &[String]) -> SwiftType {
    if let SwiftType::Member {
        base,
        name,
        arguments,
    } = ty
        && let SwiftType::Named {
            path,
            arguments: held,
        } = base.as_ref()
        && arguments.is_empty()
        && held.is_empty()
        && let [sibling] = path.as_slice()
        && siblings.contains(sibling)
    {
        return SwiftType::named(OPENED, &[sibling.as_str(), name.as_str()]);
    }
    ty.clone()
}

/// `ty`, each member of a witness enum beside the forwarding one, `Self.PartBound0.Item` or
/// `PartBound0.Item`, that the enum declares as `Any`, at any depth: `Any` itself, which no cast
/// makes a value one of.
pub(super) fn erased_siblings(
    ty: &SwiftType,
    siblings: &[(String, Vec<(String, SwiftType)>)],
) -> SwiftType {
    let each = |parts: &[SwiftType]| -> Vec<SwiftType> {
        parts
            .iter()
            .map(|part| erased_siblings(part, siblings))
            .collect()
    };
    match ty {
        SwiftType::Member {
            base,
            name,
            arguments,
        } => {
            let sibling = match base.as_ref() {
                SwiftType::Named { path, arguments } if arguments.is_empty() => {
                    path.first().filter(|_| path.len() == 1)
                }
                SwiftType::Member {
                    base: root,
                    name,
                    arguments,
                } if **root == SwiftType::Conforming && arguments.is_empty() => Some(name),
                SwiftType::Named { .. }
                | SwiftType::Member { .. }
                | SwiftType::Tuple(_)
                | SwiftType::Metatype(_)
                | SwiftType::Function { .. }
                | SwiftType::Existential(_)
                | SwiftType::Opaque(_)
                | SwiftType::Conforming
                | SwiftType::Any => None,
            };
            let erased = arguments.is_empty()
                && sibling.is_some_and(|sibling| {
                    siblings
                        .iter()
                        .find(|(known, _)| known == sibling)
                        .and_then(|(_, aliases)| aliases.iter().find(|(alias, _)| alias == name))
                        .is_some_and(|(_, alias)| *alias == SwiftType::Any)
                });
            if erased {
                return SwiftType::Any;
            }
            SwiftType::Member {
                base: Box::new(erased_siblings(base, siblings)),
                name: name.clone(),
                arguments: each(arguments),
            }
        }
        SwiftType::Named { path, arguments } => SwiftType::Named {
            path: path.clone(),
            arguments: each(arguments),
        },
        SwiftType::Tuple(parts) => SwiftType::Tuple(each(parts)),
        SwiftType::Opaque(parts) => SwiftType::Opaque(each(parts)),
        SwiftType::Metatype(inner) => {
            SwiftType::Metatype(Box::new(erased_siblings(inner, siblings)))
        }
        SwiftType::Existential(inner) => {
            SwiftType::Existential(Box::new(erased_siblings(inner, siblings)))
        }
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params),
            throws: throws.clone(),
            output: Box::new(erased_siblings(output, siblings)),
        },
        SwiftType::Conforming => SwiftType::Conforming,
        SwiftType::Any => SwiftType::Any,
    }
}

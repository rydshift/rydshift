//! The tuples a closure may take, which leave it where it is handed: Swift's compiler crashes on
//! the constant of one as it writes the thunk to a pack's elements.

use super::super::{Relation, Requirement, Type};

/// The types `requirements` say are tuples.
pub(super) fn tupled(requirements: &[Requirement]) -> Vec<Type> {
    requirements
        .iter()
        .filter(|requirement| requirement.relation == Relation::Same)
        .filter_map(
            |requirement| match (&requirement.left, &requirement.right) {
                (_, Type::Tuple(_)) => Some(requirement.left.clone()),
                (Type::Tuple(_), _) => Some(requirement.right.clone()),
                _ => None,
            },
        )
        .collect()
}

/// Whether a closure of `params` giving `output` takes a tuple, or one of `tupled`, or gives a
/// function that does. An associated type of a witness is one of `tupled` where one of them is
/// of the same witness and by the same name: the runtime's protocols equate their bounds' items
/// with their own, as `Witness1.IntoIterBound0.Item` is `Witness1.Item`.
pub(super) fn takes_tuple(params: &[(String, Type)], output: &Type, tupled: &[Type]) -> bool {
    let tuple = |ty: &Type| {
        matches!(ty, Type::Tuple(_))
            || tupled.contains(ty)
            || ends(ty)
                .is_some_and(|ends| tupled.iter().any(|known| self::ends(known) == Some(ends)))
    };
    params.iter().any(|(_, ty)| tuple(ty))
        || matches!(output, Type::Function { params, .. } if params.iter().any(tuple))
}

/// The type a member type is reached from and the member's name: `("Witness1", "Item")` of
/// `Witness1.IntoIterBound0.Item`.
fn ends(ty: &Type) -> Option<(&str, &str)> {
    match ty {
        Type::Named { path, .. } if path.len() > 1 => {
            Some((path.first()?.as_str(), path.last()?.as_str()))
        }
        Type::Member { base, name, .. } => {
            let root = match base.as_ref() {
                Type::Named { path, .. } => path.first()?.as_str(),
                Type::Member { .. } => ends(base)?.0,
                Type::Tuple(_)
                | Type::Metatype(_)
                | Type::Function { .. }
                | Type::Conforming
                | Type::Any
                | Type::Existential(_)
                | Type::Opaque(_) => return None,
            };
            Some((root, name.as_str()))
        }
        Type::Named { .. }
        | Type::Tuple(_)
        | Type::Metatype(_)
        | Type::Function { .. }
        | Type::Conforming
        | Type::Any
        | Type::Existential(_)
        | Type::Opaque(_) => None,
    }
}

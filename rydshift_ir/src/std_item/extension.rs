//! How a standard impl of `Extend` that takes references to what a collection holds steps what it
//! is handed before the collection takes it in.

use super::StdType;
use crate::types::Type;

/// The adapter Rust's impl of `Extend<&T>`, or of a pair of references, wraps the iterator in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReferencedItems {
    /// `cloned`: each item cloned by its `Clone`.
    Cloned,
    /// `copied`.
    Copied,
    /// `map`, of a pair of references to the pair it copies.
    Mapped,
}

impl ReferencedItems {
    /// How the standard impl of `Extend<element>` of `extended` steps what it is handed, where it
    /// takes references to what the collection holds.
    pub fn of(extended: &Type, element: &Type) -> Option<Self> {
        let referenced = |held: Option<&Type>| {
            matches!(element, Type::Reference { pointee, .. } if Some(pointee.as_ref()) == held)
        };
        match extended {
            Type::Std(
                StdType::Vec
                | StdType::BinaryHeap
                | StdType::LinkedList
                | StdType::BTreeSet
                | StdType::HashSet,
                parts,
            ) if referenced(parts.first()) => Some(Self::Cloned),
            Type::Std(StdType::String, _) if referenced(Some(&Type::Char)) => Some(Self::Cloned),
            Type::Std(StdType::VecDeque, parts) if referenced(parts.first()) => {
                Some(Self::Copied)
            }
            Type::Std(StdType::HashMap | StdType::BTreeMap, parts) => {
                let Type::Tuple(pair) = element else {
                    return None;
                };
                let held = |part: Option<&Type>, at: usize| {
                    matches!(part, Some(Type::Reference { pointee, .. }) if Some(pointee.as_ref()) == parts.get(at))
                };
                (pair.len() == 2 && held(pair.first(), 0) && held(pair.get(1), 1))
                    .then_some(Self::Mapped)
            }
            Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => None,
        }
    }
}

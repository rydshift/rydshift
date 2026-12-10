//! What the standard library's `into_iter` makes of one of its iterables.

use crate::std_item::StdType;
use crate::std_item::iterator_type::{Owner, StdIterator};

use super::{Ty, Type, Tys};

/// Each collection whose `into_iter` gives up its elements by value, with what owns them then.
const OWNERS: [(StdType, Owner); 8] = [
    (StdType::Vec, Owner::Vec),
    (StdType::Option, Owner::Option),
    (StdType::Result, Owner::Result),
    (StdType::VecDeque, Owner::VecDeque),
    (StdType::BinaryHeap, Owner::BinaryHeap),
    (StdType::LinkedList, Owner::LinkedList),
    (StdType::BTreeSet, Owner::BTreeSet),
    (StdType::HashSet, Owner::HashSet),
];

/// What gives up an element by value, of an iterator owned by `owner`.
fn owning(owner: Owner, item: &Type) -> (Type, Type) {
    (
        item.clone(),
        Type::Std(
            StdType::Iterated(StdIterator::Owning(owner)),
            Tys::new(vec![item.clone()]),
        ),
    )
}

impl Type {
    /// What the standard library's `into_iter` makes of a value of this type: the item and the
    /// iterator, `<Self as IntoIterator>::Item` and `IntoIter` as the IR writes them. None for a
    /// type whose impl of the crate's, or a bound in generic code, decides them.
    pub fn made_into_iterator(&self) -> Option<(Type, Type)> {
        match self {
            Type::Std(std_type, arguments) => {
                let first = arguments.first();
                if let Some((_, owner)) = OWNERS.iter().find(|(held, _)| held == std_type) {
                    return Some(owning(*owner, first?));
                }
                if matches!(std_type, StdType::HashMap | StdType::BTreeMap) {
                    let key = first?.clone();
                    let value = arguments.get(1)?.clone();
                    return Some((
                        Type::Tuple(Tys::new(vec![key.clone(), value.clone()])),
                        Type::Std(StdType::HashMapIntoIter, Tys::new(vec![key, value])),
                    ));
                }
                // A range and an iterator are their own iterators.
                if matches!(
                    std_type,
                    StdType::Range | StdType::RangeInclusive | StdType::RangeFrom
                ) {
                    return Some((first?.clone(), self.clone()));
                }
                self.iterator_item()
                    .map(|item| (item.clone(), self.clone()))
            }
            Type::Array { element, .. } => Some(owning(Owner::Array, element)),
            // A borrow of a vector, an array or a slice lends its elements.
            Type::Reference { mutable, pointee } => {
                let element: &Type = match pointee.as_ref() {
                    Type::Std(StdType::Vec, arguments) => arguments.first()?,
                    Type::Array { element, .. } | Type::Slice(element) => element,
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Reference { .. }
                    | Type::RawPointer { .. }
                    | Type::Tuple(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Host(_)
                    | Type::Adt(..)
                    | Type::Std(..) => return None,
                };
                let lent = if *mutable {
                    StdType::SliceIterMut
                } else {
                    StdType::SliceIter
                };
                Some((
                    Type::Reference {
                        mutable: *mutable,
                        pointee: Ty::new(element.clone()),
                    },
                    Type::Std(lent, Tys::new(vec![element.clone()])),
                ))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::std_item::StdType;
    use crate::std_item::iterator_type::{Owner, StdIterator};
    use crate::types::{Ty, Type, Tys};

    #[test]
    fn a_vector_gives_up_its_elements_by_value() {
        let made = Type::Std(StdType::Vec, Tys::new(vec![Type::Char])).made_into_iterator();
        assert_eq!(
            made,
            Some((
                Type::Char,
                Type::Std(
                    StdType::Iterated(StdIterator::Owning(Owner::Vec)),
                    Tys::new(vec![Type::Char])
                )
            ))
        );
    }

    #[test]
    fn a_map_gives_up_its_entries() {
        let made = Type::Std(StdType::HashMap, Tys::new(vec![Type::Char, Type::Bool]))
            .made_into_iterator();
        assert_eq!(
            made,
            Some((
                Type::Tuple(Tys::new(vec![Type::Char, Type::Bool])),
                Type::Std(
                    StdType::HashMapIntoIter,
                    Tys::new(vec![Type::Char, Type::Bool])
                )
            ))
        );
    }

    #[test]
    fn a_mutable_borrow_of_a_slice_lends_its_elements_mutably() {
        let made = Type::Reference {
            mutable: true,
            pointee: Ty::new(Type::Slice(Ty::new(Type::Char))),
        }
        .made_into_iterator();
        assert_eq!(
            made,
            Some((
                Type::Reference {
                    mutable: true,
                    pointee: Ty::new(Type::Char),
                },
                Type::Std(StdType::SliceIterMut, Tys::new(vec![Type::Char]))
            ))
        );
    }

    #[test]
    fn a_range_is_its_own_iterator() {
        let range = Type::Std(StdType::Range, Tys::new(vec![Type::Char]));
        assert_eq!(
            range.made_into_iterator(),
            Some((Type::Char, range.clone()))
        );
    }

    #[test]
    fn what_the_crate_or_a_bound_decides_is_none() {
        assert_eq!(Type::Bool.made_into_iterator(), None);
        assert_eq!(
            Type::Reference {
                mutable: false,
                pointee: Ty::new(Type::Bool),
            }
            .made_into_iterator(),
            None
        );
    }
}

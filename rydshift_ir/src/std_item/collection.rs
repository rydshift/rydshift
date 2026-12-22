//! Maps, sets, deques, and heaps.

use super::StdType;
use crate::types::Type;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum CollectionKind {
    HashMap,
    HashSet,
    BTreeMap,
    BTreeSet,
    VecDeque,
    BinaryHeap,
    LinkedList,
}

impl CollectionKind {
    /// The collection `ty` is, behind any references.
    pub fn of(ty: &Type) -> Option<Self> {
        match ty.peel_references() {
            Type::Std(standard, _) => Self::of_std(*standard),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        }
    }

    /// The collection the type `standard` of the standard library is.
    pub fn of_std(standard: StdType) -> Option<Self> {
        [
            (StdType::HashMap, Self::HashMap),
            (StdType::HashSet, Self::HashSet),
            (StdType::BTreeMap, Self::BTreeMap),
            (StdType::BTreeSet, Self::BTreeSet),
            (StdType::VecDeque, Self::VecDeque),
            (StdType::BinaryHeap, Self::BinaryHeap),
            (StdType::LinkedList, Self::LinkedList),
        ]
        .into_iter()
        .find_map(|(named, kind)| (named == standard).then_some(kind))
    }
}

/// The functions of maps, sets, deques and heaps that are not one of their own methods: a
/// method of an entry, or a standard trait a collection implements.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum CollectionFunction {
    /// `From<[T; N]>`.
    From(CollectionKind),
    /// `IntoIterator` of the collection itself.
    IntoIter(CollectionKind),
    OrInsert(CollectionKind),
    AndModify(CollectionKind),
    OrDefault(CollectionKind),
    OrInsertWith(CollectionKind),
    OrInsertWithKey(CollectionKind),
    /// `Entry::key`, and the key of an occupied or a vacant entry.
    EntryKey(CollectionKind),
    /// `Entry::insert_entry`, and `VacantEntry::insert_entry`.
    InsertEntry(CollectionKind),
    /// `OccupiedEntry::get`.
    OccupiedGet(CollectionKind),
    /// `OccupiedEntry::get_mut` and `into_mut`.
    OccupiedGetMut(CollectionKind),
    /// `OccupiedEntry::insert`: the value replaced, given back.
    OccupiedInsert(CollectionKind),
    /// `OccupiedEntry::remove`, which drops the key it takes out.
    OccupiedRemove(CollectionKind),
    OccupiedRemoveEntry(CollectionKind),
    VacantIntoKey(CollectionKind),
    /// `FromIterator`: the collection gathered from an iterator.
    Collect(CollectionKind),
    /// `FromIterator` of `Option<C>`: the collection gathered until an item is `None`, and
    /// dropped then.
    CollectOption(CollectionKind),
    /// `FromIterator` of `Result<C, E>`: the same, until an item is an error.
    CollectResult(CollectionKind),
    /// `Index`: the element at a position or the value of a key, which panics when there is
    /// none.
    Index(CollectionKind),
    ReverseNew,
    /// `num::Wrapping(value)`.
    WrappingNew,
    /// `num::Saturating(value)`.
    SaturatingNew,
    AssertUnwindSafeNew,
    /// `PeekMut::pop`: the greatest element, taken out of the heap.
    PeekMutPop,
    /// `PeekMut::refresh`: the greatest element sifted down where it was lent mutably, and
    /// whether another took its place.
    PeekMutRefresh,
}

impl CollectionFunction {
    pub fn parse(path: &str) -> Option<Self> {
        use CollectionKind::{BTreeMap, HashMap};
        Some(match path {
            "std::collections::hash::map::Entry::or_insert" => Self::OrInsert(HashMap),
            "std::collections::hash::map::Entry::and_modify" => Self::AndModify(HashMap),
            "std::collections::hash::map::Entry::or_default" => Self::OrDefault(HashMap),
            "std::collections::hash::map::Entry::or_insert_with" => Self::OrInsertWith(HashMap),
            "std::collections::hash::map::Entry::or_insert_with_key" => {
                Self::OrInsertWithKey(HashMap)
            }
            "std::collections::hash::map::Entry::key" => Self::EntryKey(HashMap),
            "std::collections::hash::map::Entry::insert_entry" => Self::InsertEntry(HashMap),
            "alloc::collections::btree::map::entry::Entry::or_insert_with_key" => {
                Self::OrInsertWithKey(BTreeMap)
            }
            "alloc::collections::btree::map::entry::Entry::key" => Self::EntryKey(BTreeMap),
            "alloc::collections::btree::map::entry::Entry::insert_entry" => {
                Self::InsertEntry(BTreeMap)
            }
            "alloc::collections::btree::map::entry::Entry::or_insert" => Self::OrInsert(BTreeMap),
            "alloc::collections::btree::map::entry::Entry::and_modify" => Self::AndModify(BTreeMap),
            "alloc::collections::btree::map::entry::Entry::or_default" => Self::OrDefault(BTreeMap),
            "alloc::collections::btree::map::entry::Entry::or_insert_with" => {
                Self::OrInsertWith(BTreeMap)
            }
            "std::collections::hash::map::OccupiedEntry::key" => Self::EntryKey(HashMap),
            "std::collections::hash::map::OccupiedEntry::get" => Self::OccupiedGet(HashMap),
            "std::collections::hash::map::OccupiedEntry::get_mut" => Self::OccupiedGetMut(HashMap),
            "std::collections::hash::map::OccupiedEntry::into_mut" => Self::OccupiedGetMut(HashMap),
            "std::collections::hash::map::OccupiedEntry::insert" => Self::OccupiedInsert(HashMap),
            "std::collections::hash::map::OccupiedEntry::remove" => Self::OccupiedRemove(HashMap),
            "std::collections::hash::map::OccupiedEntry::remove_entry" => {
                Self::OccupiedRemoveEntry(HashMap)
            }
            "std::collections::hash::map::VacantEntry::key" => Self::EntryKey(HashMap),
            "std::collections::hash::map::VacantEntry::into_key" => Self::VacantIntoKey(HashMap),
            "std::collections::hash::map::VacantEntry::insert" => Self::OrInsert(HashMap),
            "std::collections::hash::map::VacantEntry::insert_entry" => Self::InsertEntry(HashMap),
            "alloc::collections::btree::map::entry::OccupiedEntry::key" => Self::EntryKey(BTreeMap),
            "alloc::collections::btree::map::entry::OccupiedEntry::get" => {
                Self::OccupiedGet(BTreeMap)
            }
            "alloc::collections::btree::map::entry::OccupiedEntry::get_mut" => {
                Self::OccupiedGetMut(BTreeMap)
            }
            "alloc::collections::btree::map::entry::OccupiedEntry::into_mut" => {
                Self::OccupiedGetMut(BTreeMap)
            }
            "alloc::collections::btree::map::entry::OccupiedEntry::insert" => {
                Self::OccupiedInsert(BTreeMap)
            }
            "alloc::collections::btree::map::entry::OccupiedEntry::remove" => {
                Self::OccupiedRemove(BTreeMap)
            }
            "alloc::collections::btree::map::entry::OccupiedEntry::remove_entry" => {
                Self::OccupiedRemoveEntry(BTreeMap)
            }
            "alloc::collections::btree::map::entry::VacantEntry::key" => Self::EntryKey(BTreeMap),
            "alloc::collections::btree::map::entry::VacantEntry::into_key" => {
                Self::VacantIntoKey(BTreeMap)
            }
            "alloc::collections::btree::map::entry::VacantEntry::insert" => {
                Self::OrInsert(BTreeMap)
            }
            "alloc::collections::btree::map::entry::VacantEntry::insert_entry" => {
                Self::InsertEntry(BTreeMap)
            }
            "alloc::collections::binary_heap::PeekMut::pop" => Self::PeekMutPop,
            "alloc::collections::binary_heap::PeekMut::refresh" => Self::PeekMutRefresh,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{CollectionFunction, CollectionKind};

    #[test]
    fn parses_collection_functions() {
        assert_eq!(
            CollectionFunction::parse("std::collections::hash::map::Entry::or_insert"),
            Some(CollectionFunction::OrInsert(CollectionKind::HashMap))
        );
        assert_eq!(
            CollectionFunction::parse("std::collections::HashMap::unknown"),
            None
        );
    }
}

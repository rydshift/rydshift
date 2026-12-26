//! A method of a map, a set, a deque or a heap, named by its collection and its operation.
//! Every one of them is the same operation in each collection that has it.

use super::collection::CollectionKind;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CollectionCall {
    pub kind: CollectionKind,
    pub operation: CollectionOperation,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum CollectionOperation {
    New,
    WithCapacity,
    /// A hash map or set given the state that makes its hashers.
    WithHasher,
    WithCapacityAndHasher,
    /// What a hash map, a set, a deque or a heap holds before it grows, and what changes it.
    Capacity,
    Reserve,
    /// A deque's or a heap's room made exactly what it is asked for, as a vector's is.
    ReserveExact,
    /// Room as `reserve` and `reserve_exact` make it, or a `TryReserveError` where it cannot be
    /// counted or laid out.
    TryReserve,
    TryReserveExact,
    ShrinkTo,
    ShrinkToFit,
    /// The state a hash map or set makes its hashers with.
    Hasher,
    From,
    Insert,
    Get,
    GetKeyValue,
    GetMut,
    /// `HashMap::get_disjoint_mut` and its unchecked form: a borrow of each key's value.
    GetDisjointMut,
    GetOrInsertWith,
    Remove,
    RemoveEntry,
    Contains,
    ContainsKey,
    Len,
    IsEmpty,
    Clear,
    Keys,
    Values,
    /// A map's keys or values by value, the other half of each entry dropped as it is taken.
    IntoKeys,
    IntoValues,
    ValuesMut,
    Iter,
    IterMut,
    Drain,
    Retain,
    Extend,
    Entry,
    Union,
    Intersection,
    Difference,
    SymmetricDifference,
    IsSubset,
    IsSuperset,
    IsDisjoint,
    Range,
    First,
    Last,
    FirstKeyValue,
    LastKeyValue,
    PopFirst,
    PopLast,
    SplitOff,
    Append,
    Front,
    Back,
    PushFront,
    PushBack,
    PopFront,
    PopBack,
    RotateLeft,
    RotateRight,
    Truncate,
    MakeContiguous,
    Push,
    Pop,
    Peek,
    /// `BinaryHeap::peek_mut`: the guard of the greatest element, where there is one.
    PeekMut,
    IntoSortedVec,
    IntoVec,
    /// A deque's ring as the two slices it holds, from its head to the end of its buffer and
    /// from the buffer's start on.
    AsSlices,
    AsMutSlices,
    /// What a deque swaps, removes by swapping with an end, and lends at its ends.
    Swap,
    SwapRemoveFront,
    SwapRemoveBack,
    FrontMut,
    BackMut,
    /// A deque's or a tree map's elements in a range of positions or keys, lent mutably.
    RangeMut,
    RetainMut,
    /// What a list, a hash table or a tree takes out as a closure picks it, lazily.
    ExtractIf,
    /// A deque made a length, of clones of a value or of what a closure makes.
    Resize,
    ResizeWith,
    /// A sorted deque searched across the two slices of its ring.
    BinarySearch,
    BinarySearchBy,
    BinarySearchByKey,
    PartitionPoint,
    /// An end of a deque removed where a predicate holds of it.
    PopFrontIf,
    PopBackIf,
}

impl CollectionCall {
    pub fn parse(path: &str) -> Option<Self> {
        let (owner, operation) = path.rsplit_once("::")?;
        let kind = match owner {
            "std::collections::hash::map::HashMap" => CollectionKind::HashMap,
            "std::collections::hash::set::HashSet" => CollectionKind::HashSet,
            "alloc::collections::btree::map::BTreeMap" => CollectionKind::BTreeMap,
            "alloc::collections::btree::set::BTreeSet" => CollectionKind::BTreeSet,
            "alloc::collections::vec_deque::VecDeque" => CollectionKind::VecDeque,
            "alloc::collections::binary_heap::BinaryHeap" => CollectionKind::BinaryHeap,
            "alloc::collections::linked_list::LinkedList" => CollectionKind::LinkedList,
            _ => return None,
        };
        let operation = CollectionOperation::parse(operation)?;
        let hash_table = matches!(kind, CollectionKind::HashMap | CollectionKind::HashSet);
        // Only a hash map or set has a hasher, and a tree has no room of its own.
        if operation.of_hash_tables() && !hash_table {
            return None;
        }
        if operation.of_room()
            && matches!(kind, CollectionKind::BTreeMap | CollectionKind::BTreeSet)
        {
            return None;
        }
        // A hash table reserves room by its own rule, and has no exact reservation.
        if matches!(
            operation,
            CollectionOperation::ReserveExact | CollectionOperation::TryReserveExact
        ) && hash_table
        {
            return None;
        }
        // A list has only the operations of its own ends, its nodes and its elements.
        let list = kind == CollectionKind::LinkedList;
        if list && !operation.of_lists() {
            return None;
        }
        // Only a deque has these, but for those of its ends a list has too, and a tree map besides
        // lends a range mutably.
        if operation.of_deques() && kind != CollectionKind::VecDeque && !list {
            return None;
        }
        if operation == CollectionOperation::RangeMut
            && !matches!(kind, CollectionKind::VecDeque | CollectionKind::BTreeMap)
        {
            return None;
        }
        if operation == CollectionOperation::ExtractIf
            && matches!(kind, CollectionKind::VecDeque | CollectionKind::BinaryHeap)
        {
            return None;
        }
        Some(Self { kind, operation })
    }

    /// Whether the collection keeps one entry per key, so that a second one is dropped.
    pub fn keyed(self) -> bool {
        match self.kind {
            CollectionKind::HashMap
            | CollectionKind::HashSet
            | CollectionKind::BTreeMap
            | CollectionKind::BTreeSet => true,
            CollectionKind::VecDeque | CollectionKind::BinaryHeap | CollectionKind::LinkedList => {
                false
            }
        }
    }

    /// Whether the method never drops a value it is given or holds.
    pub(super) fn keeps_values(self) -> bool {
        // These remove values without returning them; a reserve drops those a hash that
        // panics leaves unplaced, and a map's keys or values by value the other halves.
        let removes = matches!(
            self.operation,
            CollectionOperation::Clear
                | CollectionOperation::Retain
                | CollectionOperation::Truncate
                | CollectionOperation::Drain
                | CollectionOperation::IntoKeys
                | CollectionOperation::IntoValues
                | CollectionOperation::Reserve
                | CollectionOperation::ReserveExact
                | CollectionOperation::TryReserve
                | CollectionOperation::TryReserveExact
                | CollectionOperation::RetainMut
                | CollectionOperation::ExtractIf
                | CollectionOperation::Resize
                | CollectionOperation::ResizeWith
        );
        // A keyed collection drops the key or element it already holds, or the one it is
        // given: an entry the key of an occupied one.
        let replaces = self.keyed()
            && matches!(
                self.operation,
                CollectionOperation::Insert
                    | CollectionOperation::Remove
                    | CollectionOperation::Extend
                    | CollectionOperation::From
                    | CollectionOperation::Append
                    | CollectionOperation::Entry
            );
        !(removes || replaces)
    }
}

/// What a deque's method is handed the impl of: its elements' `PartialEq`, `Ord` or `Clone`, or
/// the `Ord` of the key it seeks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DequeBound {
    ElementEquality,
    ElementOrder,
    KeyOrder,
    ElementClone,
}

impl CollectionOperation {
    /// The impl a deque's method of this operation is handed, where it is handed one.
    pub const fn deque_bound(self) -> Option<DequeBound> {
        Some(match self {
            Self::Contains => DequeBound::ElementEquality,
            Self::BinarySearch => DequeBound::ElementOrder,
            Self::BinarySearchByKey => DequeBound::KeyOrder,
            Self::Resize => DequeBound::ElementClone,
            Self::New
            | Self::WithCapacity
            | Self::WithHasher
            | Self::WithCapacityAndHasher
            | Self::Capacity
            | Self::Reserve
            | Self::ReserveExact
            | Self::TryReserve
            | Self::TryReserveExact
            | Self::ShrinkTo
            | Self::ShrinkToFit
            | Self::Hasher
            | Self::From
            | Self::Insert
            | Self::Get
            | Self::GetKeyValue
            | Self::GetMut
            | Self::GetDisjointMut
            | Self::GetOrInsertWith
            | Self::Remove
            | Self::RemoveEntry
            | Self::ContainsKey
            | Self::Len
            | Self::IsEmpty
            | Self::Clear
            | Self::Keys
            | Self::Values
            | Self::IntoKeys
            | Self::IntoValues
            | Self::ValuesMut
            | Self::Iter
            | Self::IterMut
            | Self::Drain
            | Self::Retain
            | Self::Extend
            | Self::Entry
            | Self::Union
            | Self::Intersection
            | Self::Difference
            | Self::SymmetricDifference
            | Self::IsSubset
            | Self::IsSuperset
            | Self::IsDisjoint
            | Self::Range
            | Self::First
            | Self::Last
            | Self::FirstKeyValue
            | Self::LastKeyValue
            | Self::PopFirst
            | Self::PopLast
            | Self::SplitOff
            | Self::Append
            | Self::Front
            | Self::Back
            | Self::PushFront
            | Self::PushBack
            | Self::PopFront
            | Self::PopBack
            | Self::RotateLeft
            | Self::RotateRight
            | Self::Truncate
            | Self::MakeContiguous
            | Self::Push
            | Self::Pop
            | Self::Peek
            | Self::PeekMut
            | Self::IntoSortedVec
            | Self::IntoVec
            | Self::AsSlices
            | Self::AsMutSlices
            | Self::Swap
            | Self::SwapRemoveFront
            | Self::SwapRemoveBack
            | Self::FrontMut
            | Self::BackMut
            | Self::RangeMut
            | Self::RetainMut
            | Self::ExtractIf
            | Self::ResizeWith
            | Self::BinarySearchBy
            | Self::PartitionPoint
            | Self::PopFrontIf
            | Self::PopBackIf => return None,
        })
    }
    /// Whether it is an operation only a hash map or set has: of its hasher.
    const fn of_hash_tables(self) -> bool {
        matches!(
            self,
            Self::WithHasher | Self::WithCapacityAndHasher | Self::Hasher
        )
    }

    /// Whether it is an operation only a deque has.
    const fn of_deques(self) -> bool {
        matches!(
            self,
            Self::AsSlices
                | Self::AsMutSlices
                | Self::Swap
                | Self::SwapRemoveFront
                | Self::SwapRemoveBack
                | Self::FrontMut
                | Self::BackMut
                | Self::RetainMut
                | Self::Resize
                | Self::ResizeWith
                | Self::BinarySearch
                | Self::BinarySearchBy
                | Self::BinarySearchByKey
                | Self::PartitionPoint
                | Self::PopFrontIf
                | Self::PopBackIf
        )
    }

    /// Whether it is an operation a list has.
    const fn of_lists(self) -> bool {
        matches!(
            self,
            Self::New
                | Self::Len
                | Self::IsEmpty
                | Self::Clear
                | Self::Contains
                | Self::Front
                | Self::Back
                | Self::FrontMut
                | Self::BackMut
                | Self::PushFront
                | Self::PushBack
                | Self::PopFront
                | Self::PopBack
                | Self::Append
                | Self::SplitOff
                | Self::Iter
                | Self::IterMut
                | Self::Extend
                | Self::From
                | Self::Retain
                | Self::RetainMut
                | Self::ExtractIf
                | Self::Remove
        )
    }

    /// Whether it reads or changes how much room the collection has.
    const fn of_room(self) -> bool {
        matches!(
            self,
            Self::Capacity
                | Self::Reserve
                | Self::ReserveExact
                | Self::TryReserve
                | Self::TryReserveExact
                | Self::ShrinkTo
                | Self::ShrinkToFit
        )
    }

    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "new" => Self::New,
            "with_capacity" => Self::WithCapacity,
            "with_hasher" => Self::WithHasher,
            "with_capacity_and_hasher" => Self::WithCapacityAndHasher,
            "capacity" => Self::Capacity,
            "reserve" => Self::Reserve,
            "reserve_exact" => Self::ReserveExact,
            "try_reserve" => Self::TryReserve,
            "try_reserve_exact" => Self::TryReserveExact,
            "shrink_to" => Self::ShrinkTo,
            "shrink_to_fit" => Self::ShrinkToFit,
            "hasher" => Self::Hasher,
            "from" => Self::From,
            "insert" => Self::Insert,
            "get" => Self::Get,
            "get_key_value" => Self::GetKeyValue,
            "get_mut" => Self::GetMut,
            "get_disjoint_mut" | "get_disjoint_unchecked_mut" => Self::GetDisjointMut,
            "get_or_insert_with" => Self::GetOrInsertWith,
            "remove" => Self::Remove,
            "remove_entry" => Self::RemoveEntry,
            "contains" => Self::Contains,
            "contains_key" => Self::ContainsKey,
            "len" => Self::Len,
            "is_empty" => Self::IsEmpty,
            "clear" => Self::Clear,
            "keys" => Self::Keys,
            "values" => Self::Values,
            "into_keys" => Self::IntoKeys,
            "into_values" => Self::IntoValues,
            "values_mut" => Self::ValuesMut,
            "iter" => Self::Iter,
            "iter_mut" => Self::IterMut,
            "drain" => Self::Drain,
            "retain" => Self::Retain,
            "extend" => Self::Extend,
            "entry" => Self::Entry,
            "union" => Self::Union,
            "intersection" => Self::Intersection,
            "difference" => Self::Difference,
            "symmetric_difference" => Self::SymmetricDifference,
            "is_subset" => Self::IsSubset,
            "is_superset" => Self::IsSuperset,
            "is_disjoint" => Self::IsDisjoint,
            "range" => Self::Range,
            "first" => Self::First,
            "last" => Self::Last,
            "first_key_value" => Self::FirstKeyValue,
            "last_key_value" => Self::LastKeyValue,
            "pop_first" => Self::PopFirst,
            "pop_last" => Self::PopLast,
            "split_off" => Self::SplitOff,
            "append" => Self::Append,
            "front" => Self::Front,
            "back" => Self::Back,
            "push_front" => Self::PushFront,
            "push_back" => Self::PushBack,
            "pop_front" => Self::PopFront,
            "pop_back" => Self::PopBack,
            "rotate_left" => Self::RotateLeft,
            "rotate_right" => Self::RotateRight,
            "truncate" => Self::Truncate,
            "make_contiguous" => Self::MakeContiguous,
            "push" => Self::Push,
            "pop" => Self::Pop,
            "peek" => Self::Peek,
            "peek_mut" => Self::PeekMut,
            "into_sorted_vec" => Self::IntoSortedVec,
            "into_vec" => Self::IntoVec,
            "as_slices" => Self::AsSlices,
            "as_mut_slices" => Self::AsMutSlices,
            "swap" => Self::Swap,
            "swap_remove_front" => Self::SwapRemoveFront,
            "swap_remove_back" => Self::SwapRemoveBack,
            "front_mut" => Self::FrontMut,
            "back_mut" => Self::BackMut,
            "range_mut" => Self::RangeMut,
            "retain_mut" => Self::RetainMut,
            "extract_if" => Self::ExtractIf,
            "resize" => Self::Resize,
            "resize_with" => Self::ResizeWith,
            "binary_search" => Self::BinarySearch,
            "binary_search_by" => Self::BinarySearchBy,
            "binary_search_by_key" => Self::BinarySearchByKey,
            "partition_point" => Self::PartitionPoint,
            "pop_front_if" => Self::PopFrontIf,
            "pop_back_if" => Self::PopBackIf,
            _ => return None,
        })
    }
}

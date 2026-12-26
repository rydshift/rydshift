//! The runtime member of a deque's method that lends an element that is an object.

use rydshift_ir::std_item::collection_method::CollectionOperation;

/// The runtime member of a deque's `operation` that lends an element that is an object, which a
/// `&mut` of is the element itself; `None` where the operation lends no element mutably.
pub(super) fn deque_object_member(operation: CollectionOperation) -> Option<&'static str> {
    Some(match operation {
        CollectionOperation::GetMut => "get",
        CollectionOperation::FrontMut => "front",
        CollectionOperation::BackMut => "back",
        CollectionOperation::RetainMut => "retain",
        CollectionOperation::ExtractIf => "extractIfValue",
        CollectionOperation::RangeMut => "range",
        CollectionOperation::PopFrontIf => "popFrontIfHeld",
        CollectionOperation::PopBackIf => "popBackIfHeld",
        CollectionOperation::New
        | CollectionOperation::WithCapacity
        | CollectionOperation::WithHasher
        | CollectionOperation::WithCapacityAndHasher
        | CollectionOperation::Capacity
        | CollectionOperation::Reserve
        | CollectionOperation::ReserveExact
        | CollectionOperation::TryReserve
        | CollectionOperation::TryReserveExact
        | CollectionOperation::ShrinkTo
        | CollectionOperation::ShrinkToFit
        | CollectionOperation::Hasher
        | CollectionOperation::From
        | CollectionOperation::Insert
        | CollectionOperation::Get
        | CollectionOperation::GetKeyValue
        | CollectionOperation::GetDisjointMut
        | CollectionOperation::GetOrInsertWith
        | CollectionOperation::Remove
        | CollectionOperation::RemoveEntry
        | CollectionOperation::Contains
        | CollectionOperation::ContainsKey
        | CollectionOperation::Len
        | CollectionOperation::IsEmpty
        | CollectionOperation::Clear
        | CollectionOperation::Keys
        | CollectionOperation::Values
        | CollectionOperation::IntoKeys
        | CollectionOperation::IntoValues
        | CollectionOperation::ValuesMut
        | CollectionOperation::Iter
        | CollectionOperation::IterMut
        | CollectionOperation::Drain
        | CollectionOperation::Retain
        | CollectionOperation::Extend
        | CollectionOperation::Entry
        | CollectionOperation::Union
        | CollectionOperation::Intersection
        | CollectionOperation::Difference
        | CollectionOperation::SymmetricDifference
        | CollectionOperation::IsSubset
        | CollectionOperation::IsSuperset
        | CollectionOperation::IsDisjoint
        | CollectionOperation::Range
        | CollectionOperation::First
        | CollectionOperation::Last
        | CollectionOperation::FirstKeyValue
        | CollectionOperation::LastKeyValue
        | CollectionOperation::PopFirst
        | CollectionOperation::PopLast
        | CollectionOperation::SplitOff
        | CollectionOperation::Append
        | CollectionOperation::Front
        | CollectionOperation::Back
        | CollectionOperation::PushFront
        | CollectionOperation::PushBack
        | CollectionOperation::PopFront
        | CollectionOperation::PopBack
        | CollectionOperation::RotateLeft
        | CollectionOperation::RotateRight
        | CollectionOperation::Truncate
        | CollectionOperation::MakeContiguous
        | CollectionOperation::Push
        | CollectionOperation::Pop
        | CollectionOperation::Peek
        | CollectionOperation::PeekMut
        | CollectionOperation::IntoSortedVec
        | CollectionOperation::IntoVec
        | CollectionOperation::AsSlices
        | CollectionOperation::AsMutSlices
        | CollectionOperation::Swap
        | CollectionOperation::SwapRemoveFront
        | CollectionOperation::SwapRemoveBack
        | CollectionOperation::Resize
        | CollectionOperation::ResizeWith
        | CollectionOperation::BinarySearch
        | CollectionOperation::BinarySearchBy
        | CollectionOperation::BinarySearchByKey
        | CollectionOperation::PartitionPoint => return None,
    })
}

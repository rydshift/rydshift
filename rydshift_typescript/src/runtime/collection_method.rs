//! The runtime member each collection operation is.

use rydshift_ir::std_item::collection_method::CollectionOperation;

pub fn collection_member(operation: CollectionOperation) -> &'static str {
    match operation {
        CollectionOperation::New => "new",
        CollectionOperation::WithCapacity => "withCapacity",
        CollectionOperation::WithHasher => "withHasher",
        CollectionOperation::WithCapacityAndHasher => "withCapacityAndHasher",
        CollectionOperation::Capacity => "capacity",
        CollectionOperation::Reserve => "reserve",
        CollectionOperation::ReserveExact => "reserveExact",
        CollectionOperation::TryReserve => "tryReserve",
        CollectionOperation::TryReserveExact => "tryReserveExact",
        CollectionOperation::ShrinkTo => "shrinkTo",
        CollectionOperation::ShrinkToFit => "shrinkToFit",
        CollectionOperation::Hasher => "hasher",
        CollectionOperation::From => "from",
        CollectionOperation::Insert => "insert",
        CollectionOperation::Get => "get",
        CollectionOperation::GetKeyValue => "getKeyValue",
        CollectionOperation::GetMut => "getMut",
        CollectionOperation::GetDisjointMut => "getDisjointMut",
        CollectionOperation::GetOrInsertWith => "getOrInsertWith",
        CollectionOperation::Remove => "remove",
        CollectionOperation::RemoveEntry => "removeEntry",
        CollectionOperation::Contains => "contains",
        CollectionOperation::ContainsKey => "containsKey",
        CollectionOperation::Len => "len",
        CollectionOperation::IsEmpty => "isEmpty",
        CollectionOperation::Clear => "clear",
        CollectionOperation::Keys => "keys",
        CollectionOperation::Values => "values",
        CollectionOperation::IntoKeys => "intoKeys",
        CollectionOperation::IntoValues => "intoValues",
        CollectionOperation::ValuesMut => "valuesMut",
        CollectionOperation::Iter => "iter",
        CollectionOperation::IterMut => "iterMut",
        CollectionOperation::Drain => "drain",
        CollectionOperation::Retain => "retain",
        CollectionOperation::Extend => "extend",
        CollectionOperation::Entry => "entry",
        CollectionOperation::Union => "union",
        CollectionOperation::Intersection => "intersection",
        CollectionOperation::Difference => "difference",
        CollectionOperation::SymmetricDifference => "symmetricDifference",
        CollectionOperation::IsSubset => "isSubset",
        CollectionOperation::IsSuperset => "isSuperset",
        CollectionOperation::IsDisjoint => "isDisjoint",
        CollectionOperation::Range => "range",
        CollectionOperation::First => "first",
        CollectionOperation::Last => "last",
        CollectionOperation::FirstKeyValue => "firstKeyValue",
        CollectionOperation::LastKeyValue => "lastKeyValue",
        CollectionOperation::PopFirst => "popFirst",
        CollectionOperation::PopLast => "popLast",
        CollectionOperation::SplitOff => "splitOff",
        CollectionOperation::Append => "append",
        CollectionOperation::Front => "front",
        CollectionOperation::Back => "back",
        CollectionOperation::PushFront => "pushFront",
        CollectionOperation::PushBack => "pushBack",
        CollectionOperation::PopFront => "popFront",
        CollectionOperation::PopBack => "popBack",
        CollectionOperation::RotateLeft => "rotateLeft",
        CollectionOperation::RotateRight => "rotateRight",
        CollectionOperation::Truncate => "truncate",
        CollectionOperation::MakeContiguous => "makeContiguous",
        CollectionOperation::Push => "push",
        CollectionOperation::Pop => "pop",
        CollectionOperation::Peek => "peek",
        CollectionOperation::PeekMut => "peekMut",
        CollectionOperation::IntoSortedVec => "intoSortedVec",
        CollectionOperation::IntoVec => "intoVec",
        CollectionOperation::AsSlices => "asSlices",
        CollectionOperation::AsMutSlices => "asMutSlices",
        CollectionOperation::Swap => "swap",
        CollectionOperation::SwapRemoveFront => "swapRemoveFront",
        CollectionOperation::SwapRemoveBack => "swapRemoveBack",
        CollectionOperation::FrontMut => "frontMut",
        CollectionOperation::BackMut => "backMut",
        CollectionOperation::RangeMut => "rangeMut",
        CollectionOperation::RetainMut => "retainMut",
        CollectionOperation::ExtractIf => "extractIf",
        CollectionOperation::Resize => "resize",
        CollectionOperation::ResizeWith => "resizeWith",
        CollectionOperation::BinarySearch => "binarySearch",
        CollectionOperation::BinarySearchBy => "binarySearchBy",
        CollectionOperation::BinarySearchByKey => "binarySearchByKey",
        CollectionOperation::PartitionPoint => "partitionPoint",
        CollectionOperation::PopFrontIf => "popFrontIf",
        CollectionOperation::PopBackIf => "popBackIf",
    }
}

/// Members that have a second form for a collection whose values are not written through
/// reference objects.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValueMember {
    Get,
    GetDisjoint,
    GetOrInsertWith,
    ValuesMut,
    IterMut,
    Retain,
    RangeMut,
    ExtractIf,
}

impl ValueMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::GetDisjoint => "getDisjointMutValue",
            Self::GetOrInsertWith => "getOrInsertWithValue",
            Self::ValuesMut => "valuesMutValue",
            Self::IterMut => "iterMutValue",
            Self::Retain => "retainValue",
            Self::RangeMut => "range",
            Self::ExtractIf => "extractIfValue",
        }
    }
}

/// The parts of the glue object a map takes to drop its entries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryGlue {
    Key,
    Value,
}

impl EntryGlue {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Key => "key",
            Self::Value => "value",
        }
    }
}

//! Slice operations.

use crate::types::Type;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum SliceFunction {
    Len,
    SplitAtMut,
    SplitAt,
    IterMut,
    Sort,
    SortBy,
    SortByKey,
    SortUnstable,
    SortUnstableBy,
    BinarySearchBy,
    PartitionPoint,
    RotateLeft,
    BinarySearch,
    Contains,
    Windows,
    Chunks,
    Concat,
    Join,
    Reverse,
    Swap,
    Last,
    FirstMut,
    LastMut,
    Get,
    GetMut,
    Fill,
    Repeat,
    CloneFromSlice,
    StartsWith,
    EndsWith,
    SortUnstableByKey,
    BinarySearchByKey,
    SplitFirstMut,
    SplitLastMut,
    SortByCachedKey,
    SelectNthUnstable,
    SelectNthUnstableBy,
    SelectNthUnstableByKey,
    IsSorted,
    IsSortedBy,
    IsSortedByKey,
}

impl SliceFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "core::slice::slice::len" => Some(Self::Len),
            "core::slice::slice::split_at_mut" => Some(Self::SplitAtMut),
            "core::slice::slice::split_at" => Some(Self::SplitAt),
            "core::slice::slice::iter_mut" => Some(Self::IterMut),
            "core::slice::slice::sort" => Some(Self::Sort),
            "core::slice::slice::sort_by" => Some(Self::SortBy),
            "core::slice::slice::sort_by_key" => Some(Self::SortByKey),
            "core::slice::slice::sort_unstable" => Some(Self::SortUnstable),
            "core::slice::slice::sort_unstable_by" => Some(Self::SortUnstableBy),
            "core::slice::slice::binary_search_by" => Some(Self::BinarySearchBy),
            "core::slice::slice::partition_point" => Some(Self::PartitionPoint),
            "core::slice::slice::rotate_left" => Some(Self::RotateLeft),
            "core::slice::slice::binary_search" => Some(Self::BinarySearch),
            "core::slice::slice::contains" => Some(Self::Contains),
            "core::slice::slice::windows" => Some(Self::Windows),
            "core::slice::slice::chunks" => Some(Self::Chunks),
            "core::slice::slice::concat" | "alloc::slice::slice::concat" => Some(Self::Concat),
            "core::slice::slice::join" | "alloc::slice::slice::join" => Some(Self::Join),
            "core::slice::slice::reverse" => Some(Self::Reverse),
            "core::slice::slice::swap" => Some(Self::Swap),
            "core::slice::slice::last" => Some(Self::Last),
            "core::slice::slice::first_mut" => Some(Self::FirstMut),
            "core::slice::slice::last_mut" => Some(Self::LastMut),
            "core::slice::slice::get" | "alloc::vec::Vec::get" => Some(Self::Get),
            "core::slice::slice::get_mut" | "alloc::vec::Vec::get_mut" => Some(Self::GetMut),
            "core::slice::slice::fill" => Some(Self::Fill),
            "core::slice::slice::repeat" | "alloc::slice::slice::repeat" => Some(Self::Repeat),
            "core::slice::slice::clone_from_slice" => Some(Self::CloneFromSlice),
            "core::slice::slice::starts_with" => Some(Self::StartsWith),
            "core::slice::slice::ends_with" => Some(Self::EndsWith),
            "core::slice::slice::sort_unstable_by_key" => Some(Self::SortUnstableByKey),
            "core::slice::slice::binary_search_by_key" => Some(Self::BinarySearchByKey),
            "core::slice::slice::split_first_mut" => Some(Self::SplitFirstMut),
            "core::slice::slice::split_last_mut" => Some(Self::SplitLastMut),
            "core::slice::slice::sort_by_cached_key" => Some(Self::SortByCachedKey),
            "core::slice::slice::select_nth_unstable" => Some(Self::SelectNthUnstable),
            "core::slice::slice::select_nth_unstable_by" => Some(Self::SelectNthUnstableBy),
            "core::slice::slice::select_nth_unstable_by_key" => Some(Self::SelectNthUnstableByKey),
            "core::slice::slice::is_sorted" => Some(Self::IsSorted),
            "core::slice::slice::is_sorted_by" => Some(Self::IsSortedBy),
            "core::slice::slice::is_sorted_by_key" => Some(Self::IsSortedByKey),
            _ => None,
        }
    }
}

/// Whether `index`, what a slice or text is indexed by, is a type generic code is handed, which
/// reaches what it does through the `SliceIndex` it is bound by.
pub fn generic_index(index: &Type) -> bool {
    matches!(
        index.peel_references(),
        Type::Parameter(_) | Type::Projection { .. }
    )
}

#[cfg(test)]
mod tests {
    use super::SliceFunction;

    #[test]
    fn parses_slice_functions() {
        assert_eq!(
            SliceFunction::parse("core::slice::slice::len"),
            Some(SliceFunction::Len)
        );
        assert_eq!(SliceFunction::parse("core::slice::slice::unknown"), None);
    }
}

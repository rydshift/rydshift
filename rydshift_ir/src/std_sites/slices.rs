sites! {
    /// A panic site used by the slices runtime family.
    pub enum SlicesSite {
        RepeatCapacityOverflow,
        SortOrderViolation,
        RotateLeft,
        ArrayCloneElement,
        SliceContainsCompare,
        SlicePartialCompareElement,
        SliceIsSortedCompare,
        SliceExtendFromSliceClone,
        SliceJoinSeparatorClone,
        SliceSortCompare,
        SliceSortByKeyCompare,
        SliceSortByCachedKeyCompare,
        SliceSortUnstableCompare,
        SliceSortUnstableByKeyCompare,
        SliceSelectNthUnstableCompare,
        SliceSelectNthUnstableByKeyCompare,
        SelectNthUnstableIndex,
    }
}

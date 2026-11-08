sites! {
    /// A panic site used by the slices runtime family.
    pub enum SlicesSite {
        RepeatCapacityOverflow,
        SortOrderViolation,
        RotateLeft,
        ArrayCloneElement,
        SliceNeElement,
        SliceContainsCompare,
        SlicePartialCompareElement,
        SliceIsSortedCompare,
        SliceExtendFromSliceClone,
        SliceFillCloneFrom,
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

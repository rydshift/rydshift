sites! {
    /// A panic site used by the slices runtime family.
    pub enum SlicesSite {
        RepeatCapacityOverflow,
        SortOrderViolation,
        RotateLeft,
        ArrayCloneElement,
        ArrayIntoIterCloneElement,
        SliceNeElement,
        SliceContainsCompare,
        SlicePartialCompareElement,
        SliceIsSortedCompare,
        SliceExtendFromSliceClone,
        SliceFillCloneFrom,
        /// The `clone_from_slice` of `clone_into` of a slice, which hands an element's
        /// `clone_from` its line.
        SliceCloneIntoElement,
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

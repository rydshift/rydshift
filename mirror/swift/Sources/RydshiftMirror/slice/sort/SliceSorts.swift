/// The sorts and selection of a mutable slice: each sorts the elements the slice views, in their
/// place, as the same sort of an array sorts its own.
extension Sorts {
    public static func sort<T, Ordered: PartialOrdWitness>(
        _ values: MutSlice<T>, _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) where Ordered.Value == T, Ordered.Other == T {
        try values.lend { (held: inout [T]) throws(Panic) in try sort(&held, ordering, layout) }
    }

    public static func sortBy<T>(
        _ values: MutSlice<T>, _ compare: @escaping (T, T) throws(Panic) -> Ordering,
        _ layout: SortLayout
    ) throws(Panic) {
        try values.lend { (held: inout [T]) throws(Panic) in try sortBy(&held, compare, layout) }
    }

    public static func sortByKey<T, K, Ordered: PartialOrdWitness>(
        _ values: MutSlice<T>, _ key: @escaping (T) throws(Panic) -> K, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == K, Ordered.Other == K {
        try values.lend { (held: inout [T]) throws(Panic) in try sortByKey(&held, key, ordering, layout, dropKey) }
    }

    public static func sortUnstable<T, Ordered: PartialOrdWitness>(
        _ values: MutSlice<T>, _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) where Ordered.Value == T, Ordered.Other == T {
        try values.lend { (held: inout [T]) throws(Panic) in try sortUnstable(&held, ordering, layout) }
    }

    public static func sortUnstableBy<T>(
        _ values: MutSlice<T>, _ compare: @escaping (T, T) throws(Panic) -> Ordering,
        _ layout: SortLayout
    ) throws(Panic) {
        try values.lend { (held: inout [T]) throws(Panic) in try sortUnstableBy(&held, compare, layout) }
    }

    public static func sortUnstableByKey<T, K, Ordered: PartialOrdWitness>(
        _ values: MutSlice<T>, _ key: @escaping (T) throws(Panic) -> K, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == K, Ordered.Other == K {
        try values.lend { (held: inout [T]) throws(Panic) in
            try sortUnstableByKey(&held, key, ordering, layout, dropKey)
        }
    }

    /// `select_nth_unstable`: what is before the element that belongs at `index`, its place, and
    /// what is after it.
    @discardableResult
    public static func selectNthUnstable<T, Ordered: PartialOrdWitness>(
        _ values: MutSlice<T>, _ index: Swift.UInt, _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) -> (MutSlice<T>, MutRef<T>, MutSlice<T>) where Ordered.Value == T, Ordered.Other == T {
        try selected(
            values, index,
            ordered(ordering, at: StdLocations.current.slices.sliceSelectNthUnstableCompare),
            layout)
    }

    /// `select_nth_unstable_by`: by the closure giving `Less`.
    @discardableResult
    public static func selectNthUnstableBy<T>(
        _ values: MutSlice<T>, _ index: Swift.UInt, _ compare: @escaping (T, T) throws(Panic) -> Ordering,
        _ layout: SortLayout
    ) throws(Panic) -> (MutSlice<T>, MutRef<T>, MutSlice<T>) {
        try selected(values, index, byOrdering(compare), layout)
    }

    /// `select_nth_unstable_by_key`: by `lt` of two keys, made for every comparison.
    @discardableResult
    public static func selectNthUnstableByKey<T, K, Ordered: PartialOrdWitness>(
        _ values: MutSlice<T>, _ index: Swift.UInt, _ key: @escaping (T) throws(Panic) -> K,
        _ ordering: Ordered.Type, _ layout: SortLayout, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> (MutSlice<T>, MutRef<T>, MutSlice<T>) where Ordered.Value == K, Ordered.Other == K {
        try selected(
            values, index,
            byKey(
                key, ordering, dropKey,
                at: StdLocations.current.slices.sliceSelectNthUnstableByKeyCompare),
            layout)
    }

    /// The elements the slice views partitioned at `index` by `isLess`, in their place: what is
    /// before it, its place, and what is after it.
    static func selected<T>(
        _ values: MutSlice<T>, _ index: Swift.UInt, _ isLess: IsLess<T>, _ layout: SortLayout
    ) throws(Panic) -> (MutSlice<T>, MutRef<T>, MutSlice<T>) {
        try values.lend { (held: inout [T]) throws(Panic) in
            try partitionAtIndex(&held, 0, held.count, Swift.Int(clamping: index), isLess, layout)
        }
        let position = Swift.Int(index)
        return (values.window(0..<position), values.place(position), values.window((position + 1)..<values.count))
    }

    public static func sortByCachedKey<T, K, Ordered: PartialOrdWitness>(
        _ values: MutSlice<T>, _ key: (T) throws(Panic) -> K, _ ordering: Ordered.Type, _ narrow: SortLayout,
        _ wide: SortLayout, _ dropKey: ((K) throws(Panic) -> Void)? = nil,
        _ dropKeyer: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == K, Ordered.Other == K {
        try values.lend { (held: inout [T]) throws(Panic) in
            try sortByCachedKey(&held, key, ordering, narrow, wide, dropKey, dropKeyer)
        }
    }
}

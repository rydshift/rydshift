/// The sorts and selection of a mutable slice: each sorts the elements the slice views, in their
/// place, as the same sort of an array sorts its own.
extension Sorts {
    public static func sort<Element, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) where Ordered.Value == Element, Ordered.Other == Element {
        try values.lend { (held: inout [Element]) throws(Panic) in try sort(&held, ordering, layout) }
    }

    public static func sortBy<Element>(
        _ values: MutSlice<Element>, _ compare: @escaping (Element, Element) throws(Panic) -> Ordering,
        _ layout: SortLayout
    ) throws(Panic) {
        try values.lend { (held: inout [Element]) throws(Panic) in try sortBy(&held, compare, layout) }
    }

    public static func sortByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        try values.lend { (held: inout [Element]) throws(Panic) in try sortByKey(&held, key, ordering, layout, dropKey) }
    }

    public static func sortUnstable<Element, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) where Ordered.Value == Element, Ordered.Other == Element {
        try values.lend { (held: inout [Element]) throws(Panic) in try sortUnstable(&held, ordering, layout) }
    }

    public static func sortUnstableBy<Element>(
        _ values: MutSlice<Element>, _ compare: @escaping (Element, Element) throws(Panic) -> Ordering,
        _ layout: SortLayout
    ) throws(Panic) {
        try values.lend { (held: inout [Element]) throws(Panic) in try sortUnstableBy(&held, compare, layout) }
    }

    public static func sortUnstableByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        try values.lend { (held: inout [Element]) throws(Panic) in
            try sortUnstableByKey(&held, key, ordering, layout, dropKey)
        }
    }

    /// `select_nth_unstable`: what is before the element that belongs at `index`, its place, and
    /// what is after it.
    @discardableResult
    public static func selectNthUnstable<Element, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ index: Swift.UInt, _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) -> (MutSlice<Element>, MutRef<Element>, MutSlice<Element>) where Ordered.Value == Element, Ordered.Other == Element {
        try selected(
            values, index,
            ordered(ordering, at: StdLocations.current.slices.sliceSelectNthUnstableCompare),
            layout)
    }

    /// `select_nth_unstable_by`: by the closure giving `Less`.
    @discardableResult
    public static func selectNthUnstableBy<Element>(
        _ values: MutSlice<Element>, _ index: Swift.UInt, _ compare: @escaping (Element, Element) throws(Panic) -> Ordering,
        _ layout: SortLayout
    ) throws(Panic) -> (MutSlice<Element>, MutRef<Element>, MutSlice<Element>) {
        try selected(values, index, byOrdering(compare), layout)
    }

    /// `select_nth_unstable_by_key`: by `lt` of two keys, made for every comparison.
    @discardableResult
    public static func selectNthUnstableByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ index: Swift.UInt, _ key: @escaping (Element) throws(Panic) -> Key,
        _ ordering: Ordered.Type, _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> (MutSlice<Element>, MutRef<Element>, MutSlice<Element>) where Ordered.Value == Key, Ordered.Other == Key {
        try selected(
            values, index,
            byKey(
                key, ordering, dropKey,
                at: StdLocations.current.slices.sliceSelectNthUnstableByKeyCompare),
            layout)
    }

    /// The elements the slice views partitioned at `index` by `isLess`, in their place: what is
    /// before it, its place, and what is after it.
    static func selected<Element>(
        _ values: MutSlice<Element>, _ index: Swift.UInt, _ isLess: IsLess<Element>, _ layout: SortLayout
    ) throws(Panic) -> (MutSlice<Element>, MutRef<Element>, MutSlice<Element>) {
        try values.lend { (held: inout [Element]) throws(Panic) in
            try partitionAtIndex(&held, 0, held.count, Swift.Int(clamping: index), isLess, layout)
        }
        let position = Swift.Int(index)
        return (values.window(0..<position), values.place(position), values.window((position + 1)..<values.count))
    }

    public static func sortByCachedKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ key: (Element) throws(Panic) -> Key, _ ordering: Ordered.Type, _ narrow: SortLayout,
        _ wide: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil,
        _ dropKeyer: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        try values.lend { (held: inout [Element]) throws(Panic) in
            try sortByCachedKey(&held, key, ordering, narrow, wide, dropKey, dropKeyer)
        }
    }
}

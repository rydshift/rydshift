// The sorts and the selection by a key that tracks its caller: Rust's makes both keys of a
// comparison on one line, `|a, b| f(a).lt(&f(b))`, each call handed its own column.

extension Sorts {
    public typealias TrackedKey<Element, Key> = (Element, Location, Location) throws(Panic) -> Key

    /// The comparison by `key`, called from `left` for the left key and `right` for the right.
    static func byTrackedKey<Element, Key, Ordered: PartialOrdWitness>(
        _ key: @escaping TrackedKey<Element, Key>, _ ordering: Ordered.Type,
        _ dropKey: ((Key) throws(Panic) -> Void)?, at location: Location, called: (left: Location, right: Location)
    ) -> IsLess<Element> where Ordered.Value == Key, Ordered.Other == Key {
        let through = StdLocations.current.library.fnMutCallMut
        return byKeys(
            { (value: Element) throws(Panic) in try key(value, called.left, through) },
            { (value: Element) throws(Panic) in try key(value, called.right, through) },
            ordering, dropKey, at: location)
    }

    public static func sortByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: inout [Element], _ key: @escaping TrackedKey<Element, Key>, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        let sites = StdLocations.current.iterators
        try stableSort(
            &values, 0, values.count,
            byTrackedKey(
                key, ordering, dropKey, at: StdLocations.current.slices.sliceSortByKeyCompare,
                called: (sites.sortByKeyLeftCalled, sites.sortByKeyRightCalled)),
            layout)
    }

    public static func sortByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ key: @escaping TrackedKey<Element, Key>, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        try values.lend { (held: inout [Element]) throws(Panic) in try sortByKey(&held, key, ordering, layout, dropKey) }
    }

    public static func sortUnstableByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: inout [Element], _ key: @escaping TrackedKey<Element, Key>, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        let sites = StdLocations.current.iterators
        try unstableSort(
            &values, 0, values.count,
            byTrackedKey(
                key, ordering, dropKey, at: StdLocations.current.slices.sliceSortUnstableByKeyCompare,
                called: (sites.sortUnstableByKeyLeftCalled, sites.sortUnstableByKeyRightCalled)),
            layout)
    }

    public static func sortUnstableByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ key: @escaping TrackedKey<Element, Key>, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        try values.lend { (held: inout [Element]) throws(Panic) in
            try sortUnstableByKey(&held, key, ordering, layout, dropKey)
        }
    }

    @discardableResult
    public static func selectNthUnstableByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: MutSlice<Element>, _ index: Swift.UInt, _ key: @escaping TrackedKey<Element, Key>,
        _ ordering: Ordered.Type, _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> (MutSlice<Element>, MutRef<Element>, MutSlice<Element>) where Ordered.Value == Key, Ordered.Other == Key {
        let sites = StdLocations.current.iterators
        return try selected(
            values, index,
            byTrackedKey(
                key, ordering, dropKey, at: StdLocations.current.slices.sliceSelectNthUnstableByKeyCompare,
                called: (sites.selectNthUnstableByKeyLeftCalled, sites.selectNthUnstableByKeyRightCalled)),
            layout)
    }
}

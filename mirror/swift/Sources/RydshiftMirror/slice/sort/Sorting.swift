/// The sorts, selection and sortedness checks of a slice, each comparing as its Rust method does:
/// `sort` by `PartialOrd::lt`, `sort_by` by the closure giving `Less`, `sort_by_key` by `lt` of
/// two keys, made for every comparison.
public enum Sorts {
    static func ordered<Element, Ordered: PartialOrdWitness>(
        _ ordering: Ordered.Type, at location: Location
    ) -> IsLess<Element>
    where Ordered.Value == Element, Ordered.Other == Element {
        { (left: Element, right: Element) throws(Panic) in try Ordered.lt(left, right, at: location) }
    }

    static func byOrdering<Element>(_ compare: @escaping (Element, Element) throws(Panic) -> Ordering) -> IsLess<Element> {
        { (left: Element, right: Element) throws(Panic) in try compare(left, right) == .Less }
    }

    /// `|a, b| f(a).lt(&f(b))`: the left key made first. Where keys have a destructor, `dropKey`
    /// drops the right one, then the left, once they are compared, and as a key or the comparison
    /// panics, as the closure's temporaries are dropped.
    static func byKey<Element, Key, Ordered: PartialOrdWitness>(
        _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ dropKey: ((Key) throws(Panic) -> Void)?, at location: Location
    ) -> IsLess<Element> where Ordered.Value == Key, Ordered.Other == Key {
        byKeys(key, key, ordering, dropKey, at: location)
    }

    /// `byKey`, the left key made by `leftKey` and the right by `rightKey`: one key that tracks its
    /// caller, handed the column of each of its two calls.
    static func byKeys<Element, Key, Ordered: PartialOrdWitness>(
        _ leftKey: @escaping (Element) throws(Panic) -> Key, _ rightKey: @escaping (Element) throws(Panic) -> Key,
        _ ordering: Ordered.Type, _ dropKey: ((Key) throws(Panic) -> Void)?, at location: Location
    ) -> IsLess<Element> where Ordered.Value == Key, Ordered.Other == Key {
        { (left: Element, right: Element) throws(Panic) in
            let leftKey = try leftKey(left)
            return try Panics.withCleanup({ () throws(Panic) -> Swift.Bool in
                let rightKey = try rightKey(right)
                return try Panics.withCleanup({ () throws(Panic) -> Swift.Bool in
                    try Ordered.lt(leftKey, rightKey, at: location)
                }) {
                    () throws(Panic) in try dropKey?(rightKey)
                }
            }) { () throws(Panic) in try dropKey?(leftKey) }
        }
    }

    public static func sort<Element, Ordered: PartialOrdWitness>(
        _ values: inout [Element], _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) where Ordered.Value == Element, Ordered.Other == Element {
        try stableSort(
            &values, 0, values.count,
            ordered(ordering, at: StdLocations.current.slices.sliceSortCompare), layout)
    }

    public static func sortBy<Element>(
        _ values: inout [Element], _ compare: @escaping (Element, Element) throws(Panic) -> Ordering,
        _ layout: SortLayout
    ) throws(Panic) {
        try stableSort(&values, 0, values.count, byOrdering(compare), layout)
    }

    public static func sortByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: inout [Element], _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        try stableSort(
            &values, 0, values.count,
            byKey(
                key, ordering, dropKey,
                at: StdLocations.current.slices.sliceSortByKeyCompare), layout)
    }

    public static func sortUnstable<Element, Ordered: PartialOrdWitness>(
        _ values: inout [Element], _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) where Ordered.Value == Element, Ordered.Other == Element {
        try unstableSort(
            &values, 0, values.count,
            ordered(ordering, at: StdLocations.current.slices.sliceSortUnstableCompare),
            layout)
    }

    public static func sortUnstableBy<Element>(
        _ values: inout [Element], _ compare: @escaping (Element, Element) throws(Panic) -> Ordering,
        _ layout: SortLayout
    ) throws(Panic) {
        try unstableSort(&values, 0, values.count, byOrdering(compare), layout)
    }

    public static func sortUnstableByKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: inout [Element], _ key: @escaping (Element) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ layout: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        try unstableSort(
            &values, 0, values.count,
            byKey(
                key, ordering, dropKey,
                at: StdLocations.current.slices.sliceSortUnstableByKeyCompare), layout)
    }

    /// `select_nth_unstable`: the element that belongs at `index` put there.
    public static func selectNthUnstable<Element, Ordered: PartialOrdWitness>(
        _ values: inout [Element], _ index: Swift.UInt, _ ordering: Ordered.Type, _ layout: SortLayout
    ) throws(Panic) where Ordered.Value == Element, Ordered.Other == Element {
        try partitionAtIndex(
            &values, 0, values.count, Swift.Int(clamping: index),
            ordered(
                ordering, at: StdLocations.current.slices.sliceSelectNthUnstableCompare), layout)
    }

    /// `sort_by_cached_key`: every key made once, in order, beside its position; the pairs sorted
    /// unstably, `layout` being the pair's; the slice permuted to match. `dropKey` is the keys'
    /// glue, where they have any: they are dropped with the vector of pairs, in the order the
    /// pairs are in once the sort ends, and as a key or a comparison panics. `dropKeyer` drops
    /// the closure, where it owns a value with a destructor: once every key is made, or as one
    /// panics, before the keys, as the iterator that made them is dropped.
    public static func sortByCachedKey<Element, Key, Ordered: PartialOrdWitness>(
        _ values: inout [Element], _ key: (Element) throws(Panic) -> Key, _ ordering: Ordered.Type, _ narrow: SortLayout,
        _ wide: SortLayout, _ dropKey: ((Key) throws(Panic) -> Void)? = nil,
        _ dropKeyer: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) where Ordered.Value == Key, Ordered.Other == Key {
        let length = values.count
        if length < 2 {
            try dropKeyer?()
            return
        }
        // A key and a `u32` position, where that pair is smaller than a key and a `usize` one.
        let layout = narrow.size < wide.size ? narrow : wide
        var indices: [(Key, Swift.Int)] = []
        indices.reserveCapacity(length)
        func dropKeys(_ pairs: [(Key, Swift.Int)]) throws(Panic) {
            guard let dropKey else { return }
            try Panics.dropAll(pairs.map { (pair: (Key, Swift.Int)) in pair.0 }, dropKey)
        }
        do {
            try Panics.withCleanup({ () throws(Panic) in
                for index in 0..<length { indices.append((try key(values[index]), index)) }
            }) { () throws(Panic) in try dropKeyer?() }
            // A pair's `lt` chains the key's `partial_cmp`, then compares the positions.
            try unstableSort(&indices, 0, length, { (left: (Key, Swift.Int), right: (Key, Swift.Int)) throws(Panic) in
                let order = try Ordered.partialCmp(
                    left.0, right.0,
                    at: StdLocations.current.slices.sliceSortByCachedKeyCompare)
                return order == .Equal ? left.1 < right.1 : order == .Less
            }, layout)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropKeys(indices) }
            throw panic
        }
        for index in 0..<length {
            var source = indices[index].1
            while source < index { source = indices[source].1 }
            indices[index].1 = source
            values.swapAt(index, source)
        }
        try dropKeys(indices)
    }

    static let isSortedChunk = 33

    /// `is_sorted`: by `le` of each pair, in chunks whose every pair is compared.
    public static func isSorted<Element, Ordered: PartialOrdWitness>(
        _ values: [Element], _ ordering: Ordered.Type
    ) throws(Panic) -> Swift.Bool where Ordered.Value == Element, Ordered.Other == Element {
        let length = values.count
        func windows(_ from: Swift.Int, _ to: Swift.Int) throws(Panic) -> Swift.Bool {
            var index = from
            while index + 1 < to {
                if !(try Ordered.le(
                    values[index], values[index + 1],
                    at: StdLocations.current.slices.sliceIsSortedCompare))
                {
                    return false
                }
                index += 1
            }
            return true
        }
        if length < isSortedChunk { return try windows(0, length) }
        var chunk = 0
        while chunk < length - isSortedChunk {
            var sorted = true
            var index = chunk
            while index + 1 < chunk + isSortedChunk {
                let ordered = try Ordered.le(
                    values[index], values[index + 1],
                    at: StdLocations.current.slices.sliceIsSortedCompare)
                sorted = ordered && sorted
                index += 1
            }
            if !sorted { return false }
            chunk += isSortedChunk - 1
        }
        return try windows(chunk, length)
    }
}

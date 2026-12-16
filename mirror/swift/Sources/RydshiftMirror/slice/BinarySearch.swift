/// Rust's binary search of a sorted slice (`slice::binary_search_by`), which halves what is left
/// without stopping at an equal element, so its steps depend only on the length and which of
/// several equal elements it finds is Rust's.
extension Slices {
    /// `partition_point`: probes the same elements, in the same order, as Rust.
    public static func partitionPoint(
        _ slice: ArraySlice<Held>, _ predicate: (Held) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Swift.UInt {
        var size = slice.count
        if size == 0 { return 0 }
        var base = 0
        while size > 1 {
            let half = size / 2
            let middle = base + half
            if try predicate(slice[slice.startIndex + middle]) { base = middle }
            size -= half
        }
        return Swift.UInt(base + (try predicate(slice[slice.startIndex + base]) ? 1 : 0))
    }

    /// `binary_search_by`: `compare` tells how each element it probes stands to what is sought.
    public static func binarySearchBy(
        _ slice: ArraySlice<Held>, _ compare: (Held) throws(Panic) -> Ordering
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> {
        try binarySearchBy(slice, probing: compare, ending: compare)
    }

    /// `binary_search_by` by a closure that tracks its caller, handed the line of each call: in
    /// the loop that halves, or where it ends.
    public static func binarySearchBy(
        _ slice: ArraySlice<Held>, _ compare: (Held, Location, Location) throws(Panic) -> Ordering
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> {
        try binarySearchBy(
            slice,
            probing: { (element: Held) throws(Panic) in try compare(element, StdLocations.current.iterators.binarySearchByLoopCalled, StdLocations.current.library.fnMutCallMut) },
            ending: { (element: Held) throws(Panic) in try compare(element, StdLocations.current.iterators.binarySearchByEndCalled, StdLocations.current.library.fnMutCallMut) })
    }

    /// `binary_search_by`, by `probing` in the loop that halves what is left and `ending` once.
    static func binarySearchBy(
        _ slice: ArraySlice<Held>, probing: (Held) throws(Panic) -> Ordering,
        ending: (Held) throws(Panic) -> Ordering
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> {
        var size = slice.count
        if size == 0 { return .err(0) }
        var base = 0
        while size > 1 {
            let half = size / 2
            let middle = base + half
            if try probing(slice[slice.startIndex + middle]) != .Greater { base = middle }
            size -= half
        }
        let ordering = try ending(slice[slice.startIndex + base])
        if ordering == .Equal { return .ok(Swift.UInt(base)) }
        return .err(Swift.UInt(ordering == .Less ? base + 1 : base))
    }

    /// `binary_search`: each element probed compared with `sought` by its `cmp`.
    public static func binarySearch<Ordered: OrdWitness>(
        _ slice: ArraySlice<Held>, _ sought: Held, _ ordering: Ordered.Type
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> where Ordered.Value == Held {
        try binarySearchBy(slice) { (element: Held) throws(Panic) in try Ordered.cmp(element, sought) }
    }

    /// `binary_search_by_key`: the key `key` makes of each element probed compared with `sought`.
    public static func binarySearchByKey<Key, Ordered: OrdWitness>(
        _ slice: ArraySlice<Held>, _ sought: Key, _ key: (Held) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> where Ordered.Value == Key {
        try binarySearchBy(slice) { (element: Held) throws(Panic) in
            let made = try key(element)
            return try Panics.withCleanup(
                { () throws(Panic) in try Ordered.cmp(made, sought) },
                { () throws(Panic) in try dropKey?(made) }
            )
        }
    }
}

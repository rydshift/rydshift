/// Rust's binary search of a sorted slice (`slice::binary_search_by`), which halves what is left
/// without stopping at an equal element, so its steps depend only on the length and which of
/// several equal elements it finds is Rust's.
extension Slices {
    /// `partition_point`: probes the same elements, in the same order, as Rust.
    public static func partitionPoint(
        _ slice: ArraySlice<T>, _ predicate: (T) throws(Panic) -> Swift.Bool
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
        _ slice: ArraySlice<T>, _ compare: (T) throws(Panic) -> Ordering
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> {
        var size = slice.count
        if size == 0 { return .err(0) }
        var base = 0
        while size > 1 {
            let half = size / 2
            let middle = base + half
            if try compare(slice[slice.startIndex + middle]) != .Greater { base = middle }
            size -= half
        }
        let ordering = try compare(slice[slice.startIndex + base])
        if ordering == .Equal { return .ok(Swift.UInt(base)) }
        return .err(Swift.UInt(ordering == .Less ? base + 1 : base))
    }

    /// `binary_search`: each element probed compared with `sought` by its `cmp`.
    public static func binarySearch<Ordered: OrdWitness>(
        _ slice: ArraySlice<T>, _ sought: T, _ ordering: Ordered.Type
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> where Ordered.Value == T {
        try binarySearchBy(slice) { (element: T) throws(Panic) in try Ordered.cmp(element, sought) }
    }

    /// `binary_search_by_key`: the key `key` makes of each element probed compared with `sought`.
    public static func binarySearchByKey<K, Ordered: OrdWitness>(
        _ slice: ArraySlice<T>, _ sought: K, _ key: (T) throws(Panic) -> K, _ ordering: Ordered.Type,
        _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> where Ordered.Value == K {
        try binarySearchBy(slice) { (element: T) throws(Panic) in
            let made = try key(element)
            return try Panics.withCleanup(
                { () throws(Panic) in try Ordered.cmp(made, sought) },
                { () throws(Panic) in try dropKey?(made) }
            )
        }
    }
}

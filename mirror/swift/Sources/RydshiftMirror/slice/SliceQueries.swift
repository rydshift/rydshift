/// What a slice is asked of its elements as Rust's `[T]` asks it: whether it begins or ends with
/// others, by the needle's `ne` on the left, and whether it is sorted, in Rust's chunks.
extension Slices {
    /// `starts_with`: as long as the needle, and `needle == &slice[..n]`.
    public static func startsWith<Compared: PartialEqWitness>(
        _ slice: ArraySlice<T>, _ needle: ArraySlice<T>, _ witness: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Value == T, Compared.Other == T {
        guard slice.count >= needle.count else { return false }
        return try equal(needle, part(slice, 0..<needle.count), witness)
    }

    /// `ends_with`: as long as the needle, and `needle == &slice[m - n..]`.
    public static func endsWith<Compared: PartialEqWitness>(
        _ slice: ArraySlice<T>, _ needle: ArraySlice<T>, _ witness: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Value == T, Compared.Other == T {
        guard slice.count >= needle.count else { return false }
        return try equal(needle, part(slice, (slice.count - needle.count)..<slice.count), witness)
    }

    /// `is_sorted`: each pair's `le`, stopping at the first that is not, where the slice is
    /// shorter than a chunk; otherwise every pair of a chunk of 33 is asked before the next,
    /// each chunk overlapping the last by one element, then those after the last whole chunk.
    public static func isSorted<Compared: PartialOrdWitness>(
        _ slice: ArraySlice<T>, _ witness: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Value == T, Compared.Other == T {
        let chunk = 33
        let elements = Array(slice)
        let ordered = { (first: T, second: T) throws(Panic) -> Swift.Bool in
            try Compared.le(first, second, at: StdLocations.current.slices.sliceIsSortedCompare)
        }
        guard elements.count >= chunk else { return try sortedFrom(elements, 0, ordered) }
        var start = 0
        while start < elements.count - chunk {
            var sorted = true
            for index in start..<(start + chunk - 1) {
                let pair = try ordered(elements[index], elements[index + 1])
                sorted = sorted && pair
            }
            if !sorted { return false }
            start += chunk - 1
        }
        return try sortedFrom(elements, start, ordered)
    }

    /// `is_sorted_by`: `compare` of each pair, from the front, until one is not ordered.
    public static func isSortedBy(
        _ slice: ArraySlice<T>, _ compare: (T, T) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Swift.Bool {
        try sortedFrom(Array(slice), 0, compare)
    }

    /// Whether `ordered` holds of each pair of `elements` from `start`, until one does not.
    static func sortedFrom(
        _ elements: [T], _ start: Swift.Int, _ ordered: (T, T) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Swift.Bool {
        var index = start
        while index + 1 < elements.count {
            if !(try ordered(elements[index], elements[index + 1])) { return false }
            index += 1
        }
        return true
    }
}

extension MutSlice {
    /// `fill` with a value whose clone is a copy: every element the value.
    public func fill(_ value: T) {
        let bounds = start..<(start + count)
        update { (held: inout [T]) in
            for index in bounds { held[index] = value }
        }
    }
}

extension Slices {
    /// `repeat` of a slice of primitives, whose size is Rust's: `count` copies of its elements,
    /// one after another. A count whose elements a `usize` does not count, or whose bytes pass
    /// `isize::MAX`, panics.
    public static func `repeat`(_ slice: ArraySlice<T>, _ count: Swift.UInt) throws(Panic) -> Vec<T> {
        guard count > 0 else { return Vec() }
        let (capacity, overflowed) = Swift.UInt(slice.count).multipliedReportingOverflow(by: count)
        let size = Swift.UInt(MemoryLayout<T>.size)
        let (bytes, past) = capacity.multipliedReportingOverflow(by: size)
        if overflowed || past || bytes > Swift.UInt(Swift.Int.max) {
            try Panics.raise(
                "capacity overflow", at: StdLocations.current.slices.repeatCapacityOverflow)
        }
        var elements: [T] = []
        guard capacity > 0 else { return Vec(elements: elements) }
        elements.reserveCapacity(Swift.Int(clamping: capacity))
        for _ in 0..<count { elements.append(contentsOf: slice) }
        return Vec(elements: elements)
    }
}

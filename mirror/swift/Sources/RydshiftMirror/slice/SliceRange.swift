/// Where Rust's `Index` of a range puts a slice of `length` elements, as positions counted from
/// its start, or the panic of a range that names nothing whole of it (`slice/index.rs`).
enum SliceRange {
    /// `start..end`.
    static func range(_ start: Swift.UInt, _ end: Swift.UInt, _ length: Swift.Int, at location: Location) throws(Panic)
        -> Swift.Range<Swift.Int>
    {
        let count = Swift.UInt(length)
        guard start <= end, end <= count else { try failed(start, end, count, at: location) }
        return Swift.Int(start)..<Swift.Int(end)
    }

    /// `start..`.
    static func from(_ start: Swift.UInt, _ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        let count = Swift.UInt(length)
        guard start <= count else { try failed(start, count, count, at: location) }
        return Swift.Int(start)..<length
    }

    /// `start..=end`: the end is past the last position only below the length, and a range that
    /// is `exhausted` starts there too.
    static func inclusive(
        _ start: Swift.UInt, _ end: Swift.UInt, _ exhausted: Swift.Bool, _ length: Swift.Int,
        at location: Location
    ) throws(Panic) -> Swift.Range<Swift.Int> {
        let count = Swift.UInt(length)
        guard end < count else { try failed(start, end, count, at: location) }
        let after = end + 1
        let first = exhausted ? after : start
        guard first <= after else { try failed(first, after, count, at: location) }
        return Swift.Int(first)..<Swift.Int(after)
    }

    /// `(start, end)`, a pair of `Bound`s: the end checked first, as `try_into_slice_range` does.
    static func bounded(
        _ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>, _ length: Swift.Int,
        at location: Location
    ) throws(Panic) -> Swift.Range<Swift.Int> {
        switch resolved(start, end, length) {
        case .positions(let positions): return positions
        case .outside(let first, let after): try failed(first, after, Swift.UInt(length), at: location)
        }
    }

    /// What `get` names of `length` elements by `(start, end)`: none where indexing panics.
    static func tryBounded(
        _ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>, _ length: Swift.Int
    ) -> Swift.Range<Swift.Int>? {
        guard case .positions(let positions) = resolved(start, end, length) else { return nil }
        return positions
    }

    /// The positions a pair of bounds names, or the start and end `slice_index_fail` reports.
    enum Resolved {
        case positions(Swift.Range<Swift.Int>)
        case outside(Swift.UInt, Swift.UInt)
    }

    /// `try_into_slice_range`.
    static func resolved(_ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>, _ length: Swift.Int) -> Resolved {
        let count = Swift.UInt(length)
        let after: Swift.UInt
        switch end {
        case .Included(let last):
            guard last < count else { return .outside(0, last) }
            after = last + 1
        case .Excluded(let bound):
            guard bound <= count else { return .outside(0, bound) }
            after = bound
        case .Unbounded:
            after = count
        }
        let first: Swift.UInt
        switch start {
        case .Excluded(let before):
            guard before < after else { return .outside(before, after) }
            first = before + 1
        case .Included(let bound):
            guard bound <= after else { return .outside(bound, after) }
            first = bound
        case .Unbounded:
            first = 0
        }
        return .positions(Swift.Int(first)..<Swift.Int(after))
    }

    /// `slice_index_fail`: why `start..end` does not index a slice of `length`.
    static func failed(_ start: Swift.UInt, _ end: Swift.UInt, _ length: Swift.UInt, at location: Location) throws(Panic) -> Never {
        if start > length {
            try Panics.raise("range start index \(start) out of range for slice of length \(length)", at: location)
        }
        if end > length {
            try Panics.raise("range end index \(end) out of range for slice of length \(length)", at: location)
        }
        if start > end {
            try Panics.raise("slice index starts at \(start) but ends at \(end)", at: location)
        }
        try Panics.raise("range end index \(end) out of range for slice of length \(length)", at: location)
    }
}

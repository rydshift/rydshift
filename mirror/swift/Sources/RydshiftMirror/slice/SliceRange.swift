/// Where Rust's `Index` of a range puts a slice of `length` elements, as positions counted from
/// its start, or the panic of a range that names nothing whole of it (`slice/index.rs`).
enum SliceRange {
    /// `start..end`.
    static func range(_ start: Swift.UInt, _ end: Swift.UInt, _ length: Swift.Int) throws(Panic)
        -> Swift.Range<Swift.Int>
    {
        let count = Swift.UInt(length)
        guard start <= end, end <= count else { try failed(start, end, count) }
        return Swift.Int(start)..<Swift.Int(end)
    }

    /// `start..`.
    static func from(_ start: Swift.UInt, _ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int> {
        let count = Swift.UInt(length)
        guard start <= count else { try failed(start, count, count) }
        return Swift.Int(start)..<length
    }

    /// `start..=end`: the end is past the last position only below the length, and a range that
    /// is `exhausted` starts there too.
    static func inclusive(
        _ start: Swift.UInt, _ end: Swift.UInt, _ exhausted: Swift.Bool, _ length: Swift.Int
    ) throws(Panic) -> Swift.Range<Swift.Int> {
        let count = Swift.UInt(length)
        guard end < count else { try failed(start, end, count) }
        let after = end + 1
        let first = exhausted ? after : start
        guard first <= after else { try failed(first, after, count) }
        return Swift.Int(first)..<Swift.Int(after)
    }

    /// `(start, end)`, a pair of `Bound`s: the end checked first, as `try_into_slice_range` does.
    static func bounded(
        _ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>, _ length: Swift.Int
    ) throws(Panic) -> Swift.Range<Swift.Int> {
        let count = Swift.UInt(length)
        let after: Swift.UInt
        switch end {
        case .Included(let last):
            guard last < count else { try failed(0, last, count) }
            after = last + 1
        case .Excluded(let bound):
            guard bound <= count else { try failed(0, bound, count) }
            after = bound
        case .Unbounded:
            after = count
        }
        let first: Swift.UInt
        switch start {
        case .Excluded(let before):
            guard before < after else { try failed(before, after, count) }
            first = before + 1
        case .Included(let bound):
            guard bound <= after else { try failed(bound, after, count) }
            first = bound
        case .Unbounded:
            first = 0
        }
        return Swift.Int(first)..<Swift.Int(after)
    }

    /// `slice_index_fail`: why `start..end` does not index a slice of `length`.
    static func failed(_ start: Swift.UInt, _ end: Swift.UInt, _ length: Swift.UInt) throws(Panic) -> Never {
        if start > length {
            try Panics.raise("range start index \(start) out of range for slice of length \(length)")
        }
        if end > length {
            try Panics.raise("range end index \(end) out of range for slice of length \(length)")
        }
        if start > end {
            try Panics.raise("slice index starts at \(start) but ends at \(end)")
        }
        try Panics.raise("range end index \(end) out of range for slice of length \(length)")
    }
}

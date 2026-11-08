/// `slice.get(range)`: the elements a range names, or none where indexing by it panics, as Rust's
/// `SliceIndex` impls of the ranges give them; and `split_at`.
extension Slices {
    /// `get(start..end)`.
    public static func getRange(_ slice: ArraySlice<T>, _ start: Swift.UInt, _ end: Swift.UInt) -> ArraySlice<T>? {
        guard start <= end, end <= Swift.UInt(slice.count) else { return nil }
        return part(slice, Swift.Int(start)..<Swift.Int(end))
    }

    /// `get(start..)`.
    public static func getFrom(_ slice: ArraySlice<T>, _ start: Swift.UInt) -> ArraySlice<T>? {
        getRange(slice, start, Swift.UInt(slice.count))
    }

    /// `get(..end)`.
    public static func getTo(_ slice: ArraySlice<T>, _ end: Swift.UInt) -> ArraySlice<T>? {
        getRange(slice, 0, end)
    }

    /// `get(start..=end)`: none where the end is at or past the length.
    public static func getThrough(_ slice: ArraySlice<T>, _ start: Swift.UInt, _ end: Swift.UInt) -> ArraySlice<T>? {
        guard end < Swift.UInt(slice.count) else { return nil }
        return getRange(slice, start, end + 1)
    }

    /// `get(range)`, of a range held as a value.
    public static func getWithin(_ slice: ArraySlice<T>, _ range: RustRange<Swift.UInt>) -> ArraySlice<T>? {
        getRange(slice, range.start, range.end)
    }

    /// `get(range)`, of an inclusive range held as a value, which starts past its end once spent.
    public static func getInclusive(_ slice: ArraySlice<T>, _ range: RustRangeInclusive<Swift.UInt>) -> ArraySlice<T>? {
        guard range.end < Swift.UInt(slice.count) else { return nil }
        let after = range.end + 1
        return getRange(slice, range.exhausted ? after : range.start, after)
    }

    /// `get((start, end))`, of a pair of `Bound`s.
    public static func getBounded(_ slice: ArraySlice<T>, _ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>)
        -> ArraySlice<T>?
    {
        guard let positions = SliceRange.tryBounded(start, end, slice.count) else { return nil }
        return part(slice, positions)
    }

    /// `split_at`: the elements before `middle`, and those from it.
    public static func splitAt(_ slice: ArraySlice<T>, _ middle: Swift.UInt, at location: Location) throws(Panic)
        -> (ArraySlice<T>, ArraySlice<T>)
    {
        guard middle <= Swift.UInt(slice.count) else { try Panics.raise("mid > len", at: location) }
        let split = Swift.Int(middle)
        return (part(slice, 0..<split), part(slice, split..<slice.count))
    }
}

extension MutSlice {
    /// The mutable view of the positions `part` names in this slice.
    private func mutable(_ part: ArraySlice<T>?) -> MutSlice<T>? {
        guard let part else { return nil }
        let offset = part.startIndex - shared.startIndex
        return window(offset..<(offset + part.count))
    }

    public func getRange(_ start: Swift.UInt, _ end: Swift.UInt) -> MutSlice<T>? {
        mutable(Slices<T>.getRange(shared, start, end))
    }

    public func getFrom(_ start: Swift.UInt) -> MutSlice<T>? {
        mutable(Slices<T>.getFrom(shared, start))
    }

    public func getTo(_ end: Swift.UInt) -> MutSlice<T>? {
        mutable(Slices<T>.getTo(shared, end))
    }

    public func getThrough(_ start: Swift.UInt, _ end: Swift.UInt) -> MutSlice<T>? {
        mutable(Slices<T>.getThrough(shared, start, end))
    }

    public func getWithin(_ range: RustRange<Swift.UInt>) -> MutSlice<T>? {
        mutable(Slices<T>.getWithin(shared, range))
    }

    public func getInclusive(_ range: RustRangeInclusive<Swift.UInt>) -> MutSlice<T>? {
        mutable(Slices<T>.getInclusive(shared, range))
    }

    public func getBounded(_ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>) -> MutSlice<T>? {
        mutable(Slices<T>.getBounded(shared, start, end))
    }
}

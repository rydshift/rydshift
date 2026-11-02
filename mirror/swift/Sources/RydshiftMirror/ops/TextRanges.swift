/// Text indexed by a range of byte positions held as a value, or by a pair of bounds, as Rust's
/// `SliceIndex<str>` impls of them slice it.
extension Str {
    /// `&s[range]` of a `Range<usize>`.
    public func within(_ range: RustRange<Swift.UInt>, at location: Location) throws(Panic) -> Str {
        try self.range(range.start, range.end, at: location)
    }

    /// `&s[range]` of a `RangeInclusive<usize>`: `start..end + 1`, from past its end where it is
    /// spent, and a panic of the range as it is where its end is past the text's last byte.
    public func inclusive(
        _ range: RustRangeInclusive<Swift.UInt>, at location: Location
    ) throws(Panic) -> Str {
        guard range.end < length else { try sliceError(range.start, range.end, at: location) }
        let after = range.end + 1
        return try self.range(range.exhausted ? after : range.start, after, at: location)
    }

    /// `&s[(start, end)]`: the positions `slice::range` makes of the bounds, which panics as an
    /// index of a slice does.
    public func bounded(
        _ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>, at location: Location
    ) throws(Panic) -> Str {
        let positions = try SliceRange.bounded(start, end, bytes.count, at: location)
        return try self.range(
            Swift.UInt(positions.lowerBound), Swift.UInt(positions.upperBound), at: location)
    }

    /// `str::get` of a `Range<usize>`.
    public func getWithin(_ range: RustRange<Swift.UInt>) -> Str? {
        getRange(range.start, range.end)
    }

    /// `str::get` of a `RangeInclusive<usize>`: none where its end is past the text's last byte.
    public func getInclusive(_ range: RustRangeInclusive<Swift.UInt>) -> Str? {
        guard range.end < length else { return nil }
        let after = range.end + 1
        return getRange(range.exhausted ? after : range.start, after)
    }

    /// `str::get` of a pair of bounds.
    public func getBounded(_ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>) -> Str? {
        guard let positions = SliceRange.tryBounded(start, end, bytes.count) else { return nil }
        return getRange(Swift.UInt(positions.lowerBound), Swift.UInt(positions.upperBound))
    }
}

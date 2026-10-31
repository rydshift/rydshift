/// A range of `usize` a `drain` takes: what it names of what holds `length` elements or bytes,
/// as `slice::range` reads its bounds, the end checked first.
public protocol SliceBounds {
    func positions(_ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int>
}

extension RustRange: SliceBounds where T == Swift.UInt {
    public func positions(_ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Included(start), .Excluded(end), length)
    }
}

/// A spent inclusive range ends before its end, as its `end_bound` says.
extension RustRangeInclusive: SliceBounds where T == Swift.UInt {
    public func positions(_ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Included(start), exhausted ? .Excluded(end) : .Included(end), length)
    }
}

extension RustRangeFrom: SliceBounds where T == Swift.UInt {
    public func positions(_ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Included(start), .Unbounded, length)
    }
}

extension Vec {
    /// `drain`: the elements the range names, which the vector gives up at once; what follows
    /// them moves up behind those before.
    public func drain<Bounds: SliceBounds>(_ range: Bounds) throws(Panic) -> Elements<T> {
        let positions = try range.positions(elements.count)
        let taken = Array(elements[positions])
        elements.removeSubrange(positions)
        return Elements(taken, .sequential)
    }
}

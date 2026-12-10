/// A range of `usize` a `drain` takes: what it names of what holds `length` elements or bytes,
/// as `slice::range` reads its bounds, the end checked first.
public protocol SliceBounds {
    func positions(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int>
}

extension RustRange: SliceBounds where Subject == Swift.UInt {
    public func positions(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Included(start), .Excluded(end), length, at: location)
    }
}

/// A spent inclusive range ends before its end, as its `end_bound` says.
extension RustRangeInclusive: SliceBounds where Subject == Swift.UInt {
    public func positions(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Included(start), exhausted ? .Excluded(end) : .Included(end), length, at: location)
    }
}

extension RustRangeFrom: SliceBounds where Subject == Swift.UInt {
    public func positions(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Included(start), .Unbounded, length, at: location)
    }
}

extension Vec {
    /// `drain`: the elements the range names, which the vector gives up at once; what follows
    /// them moves up behind those before.
    public func drain<Bounds: SliceBounds>(_ range: Bounds) throws(Panic) -> Elements<Held> {
        let positions = try range.positions(elements.count, at: StdLocations.current.collections.vecDrainRange)
        let taken = Array(elements[positions])
        elements.removeSubrange(positions)
        return Elements(taken, .sequential)
    }
}

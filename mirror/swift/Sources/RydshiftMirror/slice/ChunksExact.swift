/// `slice::ChunksExact`: runs of exactly `size` elements of a slice, what is left over past the
/// last never given, as Rust's steps them from either end. It knows how many are left, and is
/// read by position wherever.
public final class ChunksExact<T>: Iter<ArraySlice<T>> {
    var slice: ArraySlice<T>
    let size: Swift.Int

    /// The whole runs of `slice`: Rust's splits the remainder off as it is made.
    init(_ slice: ArraySlice<T>, _ size: Swift.Int) {
        self.slice = slice.prefix(slice.count - slice.count % size)
        self.size = size
    }

    /// The elements from the position `start` to `end` of what it has left.
    func part(_ start: Swift.Int, _ end: Swift.Int) -> ArraySlice<T> {
        slice[(slice.startIndex + start)..<(slice.startIndex + end)]
    }

    var left: Swift.UInt { Swift.UInt(slice.count / size) }

    override public func next() throws(Panic) -> ArraySlice<T>? {
        guard slice.count >= size else { return nil }
        let chunk = part(0, size)
        slice = slice.dropFirst(size)
        return chunk
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (left, left) }
    override public func len() throws(Panic) -> Swift.UInt { left }
    override public func count() throws(Panic) -> Swift.UInt { left }

    /// The run `index` runs on, its elements before it passed over.
    override public func nth(_ index: Swift.UInt) throws(Panic) -> ArraySlice<T>? {
        let (start, overflowed) = index.multipliedReportingOverflow(by: Swift.UInt(size))
        guard !overflowed, start < Swift.UInt(slice.count) else {
            slice = slice.prefix(0)
            return nil
        }
        slice = slice.dropFirst(Swift.Int(start))
        return try next()
    }

    override public func last() throws(Panic) -> ArraySlice<T>? { try nextBack() }

    override public func nextBack() throws(Panic) -> ArraySlice<T>? {
        guard slice.count >= size else { return nil }
        let chunk = part(slice.count - size, slice.count)
        slice = slice.prefix(slice.count - size)
        return chunk
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> ArraySlice<T>? {
        let length = left
        guard index < length else {
            slice = slice.prefix(0)
            return nil
        }
        let start = Swift.Int(length - 1 - index) * size
        let chunk = part(start, start + size)
        slice = slice.prefix(start)
        return chunk
    }

    override public var trustedLen: Swift.Bool { true }
    override public var access: Access { .coercible }
    override public var sideEffects: Swift.Bool { false }

    override public func item(at index: Swift.UInt) throws(Panic) -> ArraySlice<T> {
        let start = Swift.Int(index) * size
        return part(start, start + size)
    }
}

extension Slices {
    /// `slice.chunks_exact(size)`, of a size that must not be zero.
    public static func chunksExact(_ slice: ArraySlice<T>, _ size: Swift.UInt, at location: Location) throws(Panic) -> ChunksExact<T> {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        return ChunksExact(slice, Swift.Int(clamping: size))
    }
}

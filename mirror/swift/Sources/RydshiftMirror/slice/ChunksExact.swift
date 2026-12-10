/// `slice::ChunksExact`: runs of exactly `size` elements of a slice, what is left over past the
/// last never given, as Rust's steps them from either end. It knows how many are left, and is
/// read by position wherever.
public final class ChunksExact<Held>: Iter<ArraySlice<Held>> {
    var slice: ArraySlice<Held>
    let size: Swift.Int
    /// What is left over past the last run, which it never gives.
    let rem: ArraySlice<Held>

    /// The whole runs of `slice`: Rust's splits the remainder off as it is made.
    init(_ slice: ArraySlice<Held>, _ size: Swift.Int) {
        self.slice = slice.prefix(slice.count - slice.count % size)
        rem = slice.suffix(slice.count % size)
        self.size = size
    }

    /// The elements from the position `start` to `end` of what it has left.
    func part(_ start: Swift.Int, _ end: Swift.Int) -> ArraySlice<Held> {
        slice[(slice.startIndex + start)..<(slice.startIndex + end)]
    }

    var left: Swift.UInt { Swift.UInt(slice.count / size) }

    /// `ChunksExact::remainder`: what is left over past the last run, whatever it has given.
    public func chunksRemainder() -> ArraySlice<Held> { rem }

    override func nextImpl() throws(Panic) -> ArraySlice<Held>? {
        guard slice.count >= size else { return nil }
        let chunk = part(0, size)
        slice = slice.dropFirst(size)
        return chunk
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (left, left) }
    override func lenImpl() throws(Panic) -> Swift.UInt { left }
    override func countImpl() throws(Panic) -> Swift.UInt { left }

    /// The run `index` runs on, its elements before it passed over.
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> ArraySlice<Held>? {
        let (start, overflowed) = index.multipliedReportingOverflow(by: Swift.UInt(size))
        guard !overflowed, start < Swift.UInt(slice.count) else {
            slice = slice.prefix(0)
            return nil
        }
        slice = slice.dropFirst(Swift.Int(start))
        return try next()
    }

    override func lastImpl() throws(Panic) -> ArraySlice<Held>? { try nextBack() }

    override func nextBackImpl() throws(Panic) -> ArraySlice<Held>? {
        guard slice.count >= size else { return nil }
        let chunk = part(slice.count - size, slice.count)
        slice = slice.prefix(slice.count - size)
        return chunk
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> ArraySlice<Held>? {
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

    override var trustedLenImpl: Swift.Bool { true }
    override var accessImpl: Access { .coercible }
    override var sideEffectsImpl: Swift.Bool { false }

    override func itemImpl(at index: Swift.UInt) throws(Panic) -> ArraySlice<Held> {
        let start = Swift.Int(index) * size
        return part(start, start + size)
    }

    /// A clone lends the same slice from the same position and keeps the same chunk size.
    public enum Clone: CloneWitness {
        public typealias Value = ChunksExact<Held>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            ChunksExact(value.slice, value.size).dropsAs(value)
        }
    }
}

extension Slices {
    /// `slice.chunks_exact(size)`, of a size that must not be zero.
    public static func chunksExact(_ slice: ArraySlice<Held>, _ size: Swift.UInt, at location: Location) throws(Panic) -> ChunksExact<Held> {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        return ChunksExact(slice, Swift.Int(clamping: size))
    }
}

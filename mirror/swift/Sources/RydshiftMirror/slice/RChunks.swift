/// `slice::RChunks` and `slice::RChunksExact`: runs of `size` elements of a slice counted from its
/// end, `next` giving the last run first. `RChunks` gives the short head last; `RChunksExact`
/// leaves it out. Each knows how many are left.
public final class RChunks<Held>: Iter<ArraySlice<Held>> {
    var slice: ArraySlice<Held>
    let size: Swift.Int

    init(_ slice: ArraySlice<Held>, _ size: Swift.Int) {
        self.slice = slice
        self.size = size
    }

    /// `len().div_ceil(size)`.
    var left: Swift.UInt {
        let (whole, rest) = slice.count.quotientAndRemainder(dividingBy: size)
        return Swift.UInt(rest == 0 ? whole : whole + 1)
    }

    override func nextImpl() throws(Panic) -> ArraySlice<Held>? {
        guard !slice.isEmpty else { return nil }
        let taken = Swift.min(slice.count, size)
        let chunk = slice.suffix(taken)
        slice = slice.dropLast(taken)
        return chunk
    }

    override func nextBackImpl() throws(Panic) -> ArraySlice<Held>? {
        guard !slice.isEmpty else { return nil }
        let remainder = slice.count % size
        let taken = remainder == 0 ? size : remainder
        let chunk = slice.prefix(taken)
        slice = slice.dropFirst(taken)
        return chunk
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (left, left) }
    override func lenImpl() throws(Panic) -> Swift.UInt { left }
    override func countImpl() throws(Panic) -> Swift.UInt { left }

    /// A clone lends the same slice from the same place, in runs of the same size.
    public enum Clone: CloneWitness {
        public typealias Value = RChunks<Held>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            RChunks(value.slice, value.size).dropsAs(value)
        }
    }
}

public final class RChunksExact<Held>: Iter<ArraySlice<Held>> {
    var slice: ArraySlice<Held>
    let size: Swift.Int
    /// The short head before the first run, which it never gives.
    let rem: ArraySlice<Held>

    /// The whole runs of `slice`, counted from its end: Rust's splits the head off as it is made.
    init(_ slice: ArraySlice<Held>, _ size: Swift.Int) {
        self.slice = slice.dropFirst(slice.count % size)
        rem = slice.prefix(slice.count % size)
        self.size = size
    }

    var left: Swift.UInt { Swift.UInt(slice.count / size) }

    /// `RChunksExact::remainder`: what is left over before the first run, whatever it has given.
    public func chunksRemainder() -> ArraySlice<Held> { rem }

    override func nextImpl() throws(Panic) -> ArraySlice<Held>? {
        guard slice.count >= size else { return nil }
        let chunk = slice.suffix(size)
        slice = slice.dropLast(size)
        return chunk
    }

    override func nextBackImpl() throws(Panic) -> ArraySlice<Held>? {
        guard slice.count >= size else { return nil }
        let chunk = slice.prefix(size)
        slice = slice.dropFirst(size)
        return chunk
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (left, left) }
    override func lenImpl() throws(Panic) -> Swift.UInt { left }
    override func countImpl() throws(Panic) -> Swift.UInt { left }

    public enum Clone: CloneWitness {
        public typealias Value = RChunksExact<Held>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            let copy = RChunksExact(value.slice, value.size)
            return copy.dropsAs(value)
        }
    }
}

extension Slices {
    /// `slice.rchunks(size)`, of a size that must not be zero.
    public static func rchunks(_ slice: ArraySlice<Held>, _ size: Swift.UInt, at location: Location) throws(Panic) -> RChunks<Held> {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        return RChunks(slice, Swift.Int(clamping: size))
    }

    /// `slice.rchunks_exact(size)`, of a size that must not be zero.
    public static func rchunksExact(_ slice: ArraySlice<Held>, _ size: Swift.UInt, at location: Location) throws(Panic) -> RChunksExact<Held> {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        return RChunksExact(slice, Swift.Int(clamping: size))
    }
}

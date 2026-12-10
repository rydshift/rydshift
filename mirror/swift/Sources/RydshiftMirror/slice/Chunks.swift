/// `slice::Chunks`: runs of `size` elements of a slice, the last one what is left over, as Rust's
/// steps them from either end. It knows how many are left, and is read by position wherever.
public final class Chunks<Held>: Iter<ArraySlice<Held>> {
    var slice: ArraySlice<Held>
    let size: Swift.Int

    init(_ slice: ArraySlice<Held>, _ size: Swift.Int) {
        self.slice = slice
        self.size = size
    }

    /// The elements from the position `start` to `end` of what it has left.
    func part(_ start: Swift.Int, _ end: Swift.Int) -> ArraySlice<Held> {
        slice[(slice.startIndex + start)..<(slice.startIndex + end)]
    }

    /// `len().div_ceil(size)`.
    var left: Swift.UInt {
        let (whole, rest) = slice.count.quotientAndRemainder(dividingBy: size)
        return Swift.UInt(rest == 0 ? whole : whole + 1)
    }

    override func nextImpl() throws(Panic) -> ArraySlice<Held>? {
        guard !slice.isEmpty else { return nil }
        let chunk = part(0, Swift.min(slice.count, size))
        slice = slice.dropFirst(chunk.count)
        return chunk
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (left, left) }
    override func lenImpl() throws(Panic) -> Swift.UInt { left }
    override func countImpl() throws(Panic) -> Swift.UInt { left }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> ArraySlice<Held>? {
        let (start, overflowed) = index.multipliedReportingOverflow(by: Swift.UInt(size))
        guard !overflowed, start < Swift.UInt(slice.count) else {
            slice = slice.prefix(0)
            return nil
        }
        let first = Swift.Int(start)
        let chunk = part(first, first + Swift.min(slice.count - first, size))
        slice = slice.dropFirst(first + chunk.count)
        return chunk
    }

    override func lastImpl() throws(Panic) -> ArraySlice<Held>? {
        guard !slice.isEmpty else { return nil }
        let start = (slice.count - 1) / size * size
        return part(start, slice.count)
    }

    override func nextBackImpl() throws(Panic) -> ArraySlice<Held>? {
        guard !slice.isEmpty else { return nil }
        let remainder = slice.count % size
        let length = remainder != 0 ? remainder : size
        let chunk = part(slice.count - length, slice.count)
        slice = slice.prefix(slice.count - length)
        return chunk
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> ArraySlice<Held>? {
        let length = left
        guard index < length else {
            slice = slice.prefix(0)
            return nil
        }
        let start = Swift.Int(length - 1 - index) * size
        let chunk = part(start, start + Swift.min(slice.count - start, size))
        slice = slice.prefix(start)
        return chunk
    }

    override var trustedLenImpl: Swift.Bool { true }
    override var accessImpl: Access { .coercible }
    override var sideEffectsImpl: Swift.Bool { false }

    override func itemImpl(at index: Swift.UInt) throws(Panic) -> ArraySlice<Held> {
        let start = Swift.Int(index) * size
        return part(start, start + Swift.min(slice.count - start, size))
    }
}

extension Slices {
    /// `slice.chunks(size)`, of a size that must not be zero.
    public static func chunks(_ slice: ArraySlice<Held>, _ size: Swift.UInt, at location: Location) throws(Panic) -> Chunks<Held> {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        return Chunks(slice, Swift.Int(clamping: size))
    }
}

extension Chunks {
    /// `Chunks`' `Clone`: the runs it has left of the slice it borrows.
    public enum Clone: CloneWitness {
        public typealias Value = Chunks<Held>

        public static func clone(_ value: Chunks<Held>, at location: Location) throws(Panic) -> Chunks<Held> {
            Chunks(value.slice, value.size).dropsAs(value)
        }
    }
}

/// `slice::ChunksMut`: runs of `size` elements of a mutable slice, each a window of it the program
/// changes in place, the last one what is left over, stepped from either end as Rust's are.
public final class ChunksMut<T>: Iter<MutSlice<T>> {
    var rest: MutSlice<T>
    let size: Swift.Int

    init(_ rest: MutSlice<T>, _ size: Swift.Int) {
        self.rest = rest
        self.size = size
    }

    /// `len().div_ceil(size)`.
    var left: Swift.UInt {
        let (whole, remainder) = rest.count.quotientAndRemainder(dividingBy: size)
        return Swift.UInt(remainder == 0 ? whole : whole + 1)
    }

    override public func next() throws(Panic) -> MutSlice<T>? {
        guard rest.count > 0 else { return nil }
        let taken = Swift.min(rest.count, size)
        let chunk = rest.rest(0, rest.count - taken)
        rest = rest.rest(taken, 0)
        return chunk
    }

    override public func nextBack() throws(Panic) -> MutSlice<T>? {
        guard rest.count > 0 else { return nil }
        let remainder = rest.count % size
        let taken = remainder == 0 ? size : remainder
        let chunk = rest.rest(rest.count - taken, 0)
        rest = rest.rest(0, taken)
        return chunk
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (left, left) }
    override public func len() throws(Panic) -> Swift.UInt { left }
    override public func count() throws(Panic) -> Swift.UInt { left }
}

extension MutSlice {
    /// `chunks_exact_mut`: a size of zero panics and a short tail is not iterated.
    public func chunksExactMut(
        _ size: Swift.UInt, at location: Location
    ) throws(Panic) -> ChunksMut<T> {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        let exactCount = count - count % Swift.Int(clamping: size)
        return ChunksMut(rest(0, count - exactCount), Swift.Int(clamping: size))
    }

    /// `chunks_mut`: a size of zero panics.
    public func chunksMut(_ size: Swift.UInt, at location: Location) throws(Panic) -> ChunksMut<T> {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        return ChunksMut(self, Swift.Int(clamping: size))
    }
}

/// `slice::ChunksMut`, `ChunksExactMut`, `RChunksMut` and `RChunksExactMut`: runs of `size`
/// elements of a mutable slice, each a window of it the program changes in place, stepped from
/// either end as Rust's are. The runs are counted from the end the slice is anchored at, so a
/// short run is the one farthest from it.
public final class ChunksMut<Element>: Iter<MutSlice<Element>>, LeftOverRuns {
    /// Which end the runs are counted from: the front for `chunks_mut`, the back for
    /// `rchunks_mut`, and so the end `next` takes a run from.
    enum Anchor {
        case front
        case back
    }

    var rest: MutSlice<Element>
    let size: Swift.Int
    let anchor: Anchor
    /// What exact runs leave over, which they never give: nothing where the runs are not exact.
    let leftOver: MutSlice<Element>
    /// Whether the short run is left out, which `Debug` writes as the type it makes.
    let exact: Swift.Bool
    /// Whether an `nth` asked past the end, which leaves Rust's `v` empty and dangling.
    var emptied = false

    init(
        _ rest: MutSlice<Element>, _ size: Swift.Int, _ anchor: Anchor, exact: Swift.Bool,
        leftOver: MutSlice<Element>
    ) {
        self.rest = rest
        self.size = size
        self.anchor = anchor
        self.exact = exact
        self.leftOver = leftOver
    }

    /// `ChunksExactMut::into_remainder` and `RChunksExactMut::into_remainder`: what is left over,
    /// lent mutably for as long as the slice was.
    var leftOverRun: MutSlice<Element> { leftOver }

    /// `len().div_ceil(size)`.
    var left: Swift.UInt {
        let (whole, remainder) = rest.count.quotientAndRemainder(dividingBy: size)
        return Swift.UInt(remainder == 0 ? whole : whole + 1)
    }

    /// The first `taken` elements of what is left, which it then no longer holds.
    func takeFront(_ taken: Swift.Int) -> MutSlice<Element> {
        let chunk = rest.rest(0, rest.count - taken)
        rest = rest.rest(taken, 0)
        return chunk
    }

    /// The last `taken` elements of what is left, which it then no longer holds.
    func takeBack(_ taken: Swift.Int) -> MutSlice<Element> {
        let chunk = rest.rest(rest.count - taken, 0)
        rest = rest.rest(0, taken)
        return chunk
    }

    /// The length of the run farthest from the anchor: what is left over, or a whole run.
    var farthest: Swift.Int {
        let remainder = rest.count % size
        return remainder == 0 ? size : remainder
    }

    override func nextImpl() throws(Panic) -> MutSlice<Element>? {
        guard rest.count > 0 else { return nil }
        let taken = Swift.min(rest.count, size)
        switch anchor {
        case .front: return takeFront(taken)
        case .back: return takeBack(taken)
        }
    }

    override func nextBackImpl() throws(Panic) -> MutSlice<Element>? {
        guard rest.count > 0 else { return nil }
        switch anchor {
        case .front: return takeBack(farthest)
        case .back: return takeFront(farthest)
        }
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> MutSlice<Element>? {
        let found = try super.nthImpl(index)
        if found == nil { emptied = true }
        return found
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> MutSlice<Element>? {
        let found = try super.nthBackImpl(index)
        if found == nil { emptied = true }
        return found
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (left, left) }
    override func lenImpl() throws(Panic) -> Swift.UInt { left }
    override func countImpl() throws(Panic) -> Swift.UInt { left }
}

extension MutSlice {
    /// The runs of a size that must not be zero, counted from `anchor`, the short one left out
    /// where `exact`.
    func runs(
        _ size: Swift.UInt, _ anchor: ChunksMut<Subject>.Anchor, exact: Swift.Bool, at location: Location
    ) throws(Panic) -> ChunksMut<Subject> {
        guard size != 0 else { try Panics.raise("chunk size must be non-zero", at: location) }
        let whole = Swift.Int(clamping: size)
        guard exact else {
            return ChunksMut(self, whole, anchor, exact: false, leftOver: rest(count, 0))
        }
        let over = count % whole
        switch anchor {
        case .front:
            return ChunksMut(rest(0, over), whole, anchor, exact: true, leftOver: rest(count - over, 0))
        case .back:
            return ChunksMut(rest(over, 0), whole, anchor, exact: true, leftOver: rest(0, count - over))
        }
    }

    /// `chunks_mut`: a size of zero panics.
    public func chunksMut(_ size: Swift.UInt, at location: Location) throws(Panic) -> ChunksMut<Subject> {
        try runs(size, .front, exact: false, at: location)
    }

    /// `chunks_exact_mut`: a size of zero panics and a short tail is not iterated.
    public func chunksExactMut(_ size: Swift.UInt, at location: Location) throws(Panic) -> ChunksMut<Subject> {
        try runs(size, .front, exact: true, at: location)
    }

    /// `rchunks_mut`: runs counted from the end, the short head last.
    public func rchunksMut(_ size: Swift.UInt, at location: Location) throws(Panic) -> ChunksMut<Subject> {
        try runs(size, .back, exact: false, at: location)
    }

    /// `rchunks_exact_mut`: runs counted from the end, the short head not iterated.
    public func rchunksExactMut(_ size: Swift.UInt, at location: Location) throws(Panic) -> ChunksMut<Subject> {
        try runs(size, .back, exact: true, at: location)
    }
}

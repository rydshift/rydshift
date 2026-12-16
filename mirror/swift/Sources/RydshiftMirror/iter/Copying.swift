// `copied` and `cloned`: a copy of a value Swift holds is the value, so each steps what it adapts
// as Rust's does, from where Rust's calls it, while its own type and `Debug` stay distinct.

/// The methods of its source an adapter of these calls, each of which Rust's calls at a site of
/// its own.
enum CopyingCall {
    case next, nextBack, sizeHint, len, isEmpty, fold, rfold, tryFold, tryRfold
}

/// An adapter whose items are what `source` gives.
public class CopyingIter<Item>: Iter<Item> {
    var source: Iter<Item>

    init(_ source: Iter<Item>) {
        self.source = source
    }

    /// Where it calls the source's `call`, where it calls it itself.
    func site(_ call: CopyingCall) -> Location? { nil }

    override func discardImpl(_ item: Item) throws(Panic) { try source.discard(item) }
    override func nextImpl() throws(Panic) -> Item? {
        guard let at = site(.next) else { return try source.next() }
        return try source.next(at: at)
    }
    override func nextBackImpl() throws(Panic) -> Item? {
        guard let at = site(.nextBack) else { return try source.nextBack() }
        return try source.nextBack(at: at)
    }
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        guard let at = site(.sizeHint) else { return try source.sizeHint() }
        return try source.sizeHint(at: at)
    }
    override func dropImpl() throws(Panic) { try source.drop() }
    override func lenImpl() throws(Panic) -> Swift.UInt {
        guard let at = site(.len) else { return try source.len() }
        return try source.len(at: at)
    }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool {
        guard let at = site(.isEmpty) else { return try source.isEmpty() }
        return try source.isEmpty(at: at)
    }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override var accessImpl: Access { source.access }
    override var sideEffectsImpl: Swift.Bool { source.sideEffects }
    /// `InPlaceIterable`, as `Copied` and `Cloned` are of what they adapt.
    override var inPlaceImpl: VecBuffer? { source.inPlace }
    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        try source.item(at: index)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let at = site(.fold) else { return try source.fold(initial, folder) }
        return try source.fold(initial, at: at, folder)
    }
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let at = site(.rfold) else { return try source.rfold(initial, folder) }
        return try source.rfold(initial, at: at, folder)
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let at = site(.tryFold) else { return try source.tryFold(initial, folder) }
        return try source.tryFold(initial, at: at, folder)
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let at = site(.tryRfold) else { return try source.tryRfold(initial, folder) }
        return try source.tryRfold(initial, at: at, folder)
    }
}

/// Rust's `Copied`, which also hands its source `count`, `last`, `nth`, `advance_by` and
/// `advance_back_by`.
public final class CopiedIter<Item>: CopyingIter<Item> {
    override func site(_ call: CopyingCall) -> Location? {
        switch call {
        case .next: return StdLocations.current.iterators.copiedNextNext
        case .nextBack: return StdLocations.current.iterators.copiedNextBackNextBack
        case .sizeHint: return StdLocations.current.iterators.copiedSizeHintSizeHint
        case .len: return StdLocations.current.iterators.copiedLenLen
        case .isEmpty: return StdLocations.current.iterators.copiedIsEmptyIsEmpty
        case .fold: return StdLocations.current.iterators.copiedFoldFold
        case .rfold: return StdLocations.current.iterators.copiedRfoldRfold
        case .tryFold: return StdLocations.current.iterators.copiedTryFoldTryFold
        case .tryRfold: return StdLocations.current.iterators.copiedTryRfoldTryRfold
        }
    }

    override func locatedFoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: @escaping (Accumulated, Item, Location, Location) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try fold(initial, handing(folder, at: StdLocations.current.iterators.copiedFoldCalled))
    }
    override func locatedRfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: @escaping (Accumulated, Item, Location, Location) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try rfold(initial, handing(folder, at: StdLocations.current.iterators.copiedRfoldCalled))
    }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBy(count, at: StdLocations.current.iterators.copiedAdvanceByAdvanceBy)
    }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count, at: StdLocations.current.iterators.copiedAdvanceBackByAdvanceBackBy)
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try source.nth(index, at: StdLocations.current.iterators.copiedNthNth)
    }
    override func countImpl() throws(Panic) -> Swift.UInt {
        try source.count(at: StdLocations.current.iterators.copiedCountSource)
    }
    override func lastImpl() throws(Panic) -> Item? {
        try source.last(at: StdLocations.current.iterators.copiedLastSource)
    }
}

/// Rust's `Cloned`: a map of what it adapts by `Clone`, which calls the source where Rust's
/// `Cloned` does; Rust's defaults stand for the methods it does not hand on.
public final class ClonedIter<Item>: CopyingIter<Item> {
    var mapped: MapIter<Item, Item>

    /// The map, which calls the source at `Cloned`'s sites itself.
    init(_ mapped: MapIter<Item, Item>) {
        self.mapped = mapped
        super.init(mapped)
    }
}

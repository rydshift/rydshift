// `fuse`, the adapter of `Iterator` that gives nothing once its source has given nothing.

/// `fuse`: the iterator until it ends, let go of then, and nothing after.
public final class FuseIter<Item>: Iter<Item> {
    var source: Iter<Item>?
    /// What its type is, whatever it holds now.
    var trusted: Swift.Bool
    var reading: Access
    var effects: Swift.Bool
    /// Whether it fuses a `FusedIterator`, which Rust's keeps and asks again once it ends.
    var keeps: Swift.Bool

    init(_ source: Iter<Item>, keeps: Swift.Bool) {
        self.source = source
        trusted = source.trustedLen
        reading = source.access
        effects = source.sideEffects
        self.keeps = keeps
    }

    /// A clone's, or a crossing's: what `original` adapts made again, while it still adapts it.
    init<Original>(_ source: Iter<Item>?, as original: FuseIter<Original>) {
        self.source = source
        trusted = original.trusted
        reading = original.reading
        effects = original.effects
        keeps = original.keeps
    }

    /// `and_then_or_clear`: what `step` gives of the source, which is let go of once it gives
    /// nothing.
    private func stepped(_ step: (Iter<Item>) throws(Panic) -> Item?) throws(Panic) -> Item? {
        guard let running = source else { return nil }
        if let value = try step(running) { return value }
        try clear(running)
        return nil
    }

    /// Lets go of the ended source, unless it is fused and kept.
    private func clear(_ running: Iter<Item>) throws(Panic) {
        if keeps { return }
        source = nil
        try running.drop()
    }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try source?.drop()
    }

    /// Of Rust's two impls, the one for a source Rust knows to be fused, or the other.
    private func site(_ fused: Location, _ other: Location) -> Location {
        keeps ? fused : other
    }

    override func nextImpl() throws(Panic) -> Item? {
        // The other impl hands `Iterator::next` to `and_then_or_clear`, which calls it through its shim.
        try stepped { (running: Iter<Item>) throws(Panic) in
            try running.next(at: site(StdLocations.current.iterators.fusedImplNextNext, StdLocations.current.iterators.fnShimNext))
        }
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in
            try running.nextBack(at: site(StdLocations.current.iterators.fusedImplNextBackNextBack, StdLocations.current.iterators.fuseImplNextBackNextBack))
        }
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in
            try running.nth(index, at: site(StdLocations.current.iterators.fusedImplNthNth, StdLocations.current.iterators.fuseImplNthNth))
        }
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in
            try running.nthBack(index, at: site(StdLocations.current.iterators.fusedImplNthBackNthBack, StdLocations.current.iterators.fuseImplNthBackNthBack))
        }
    }

    /// As Rust's: the source's `find` and `rfind`, which Rust's `Fuse` overrides its own with.
    override func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item?? {
        .some(try stepped { (running: Iter<Item>) throws(Panic) in
            try running.find(predicate, at: site(StdLocations.current.iterators.fusedImplFindFind, StdLocations.current.iterators.fuseImplFindFind))
        })
    }
    override func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        try ownFindImpl(predicate)
    }
    override func ownRfindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        .some(try stepped { (running: Iter<Item>) throws(Panic) in
            try running.rfind(predicate, at: site(StdLocations.current.iterators.fusedImplRfindRfind, StdLocations.current.iterators.fuseImplRfindRfind))
        })
    }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard let running = source else { return count }
        let left = try running.advanceBy(count, at: site(StdLocations.current.iterators.fusedImplAdvanceByAdvanceBy, StdLocations.current.iterators.fuseImplAdvanceByAdvanceBy))
        if left != 0 { try clear(running) }
        return left
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source?.sizeHint(at: StdLocations.current.iterators.fuseSizeHintSizeHint) ?? (0, 0) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source?.len(at: StdLocations.current.iterators.fuseLenLen) ?? 0 }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source?.isEmpty(at: StdLocations.current.iterators.fuseIsEmptyIsEmpty) ?? true }
    override var trustedLenImpl: Swift.Bool { trusted }
    override var accessImpl: Access { reading }
    override var sideEffectsImpl: Swift.Bool { effects }

    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        guard let running = source else { fatalError("an item read by position of an ended fuse") }
        return try running.item(at: index)
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        try source?.count(at: StdLocations.current.iterators.fuseCountSource) ?? 0
    }
    override func lastImpl() throws(Panic) -> Item? {
        try source?.last(at: StdLocations.current.iterators.fuseLastSource)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let running = source else { return initial }
        return try running.fold(initial, at: StdLocations.current.iterators.fuseFoldFold, folder)
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let running = source else { return initial }
        return try running.rfold(initial, at: StdLocations.current.iterators.fuseRfoldRfold, folder)
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let running = source else { return .proceed(initial) }
        let flow = try running.tryFold(initial, at: site(StdLocations.current.iterators.fusedImplTryFoldTryFold, StdLocations.current.iterators.fuseImplTryFoldTryFold), folder)
        if case .proceed = flow { try clear(running) }
        return flow
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let running = source else { return .proceed(initial) }
        let flow = try running.tryRfold(initial, at: site(StdLocations.current.iterators.fusedImplTryRfoldTryRfold, StdLocations.current.iterators.fuseImplTryRfoldTryRfold), folder)
        if case .proceed = flow { try clear(running) }
        return flow
    }
}

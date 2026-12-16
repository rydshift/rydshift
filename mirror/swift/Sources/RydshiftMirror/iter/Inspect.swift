/// `inspect`: runs its closure before it gives each item.
public final class InspectIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Item>
    var inspector: (Item) throws(Panic) -> Void
    var remaking: Owning<Item, Void>?
    /// An inspector that tracks its caller, handed where each method calls it.
    var located: ((Item, Location, Location) throws(Panic) -> Void)? = nil

    init(_ source: Iter<Item>, _ inspector: @escaping (Item) throws(Panic) -> Void) {
        self.source = source
        self.inspector = inspector
        remaking = nil
    }

    init(_ source: Iter<Item>, _ remaking: Owning<Item, Void>) {
        self.source = source
        inspector = { (value: Item) throws(Panic) in try remaking.call(value) }
        self.remaking = remaking
    }

    convenience init(_ source: Iter<Item>, located: @escaping (Item, Location, Location) throws(Panic) -> Void) {
        self.init(source, unsited(located))
        self.located = located
    }

    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        let inspector = sited(self.inspector, located, at: StdLocations.current.iterators.inspectNextCalled)
        guard let value = try source.next(at: StdLocations.current.iterators.inspectNextNext) else { return nil }
        try source.guarding(value) { () throws(Panic) in try inspector(value) }
        return value
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        let inspector = sited(self.inspector, located, at: StdLocations.current.iterators.inspectNextBackCalled)
        guard let value = try source.nextBack(at: StdLocations.current.iterators.inspectNextBackNextBack) else { return nil }
        try source.guarding(value) { () throws(Panic) in try inspector(value) }
        return value
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint(at: StdLocations.current.iterators.inspectSizeHintSizeHint) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len(at: StdLocations.current.iterators.inspectLenLen) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source.isEmpty(at: StdLocations.current.iterators.inspectIsEmptyIsEmpty) }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        let inspector = sited(self.inspector, located, at: StdLocations.current.iterators.inspectFoldCalled)
        return try source.fold(initial, at: StdLocations.current.iterators.inspectFoldFold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        let inspector = sited(self.inspector, located, at: StdLocations.current.iterators.inspectRfoldCalled)
        return try source.rfold(initial, at: StdLocations.current.iterators.inspectRfoldRfold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let inspector = sited(self.inspector, located, at: StdLocations.current.iterators.inspectTryFoldCalled)
        return try source.tryFold(initial, at: StdLocations.current.iterators.inspectTryFoldTryFold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let inspector = sited(self.inspector, located, at: StdLocations.current.iterators.inspectTryRfoldCalled)
        return try source.tryRfold(initial, at: StdLocations.current.iterators.inspectTryRfoldTryRfold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }
}

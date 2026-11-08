/// `inspect`: runs its closure before it gives each item.
public final class InspectIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Item>
    var inspector: (Item) throws(Panic) -> Void
    var remaking: Owning<Item, Void>?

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

    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        try source.guarding(value) { () throws(Panic) in try inspector(value) }
        return value
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        guard let value = try source.nextBack() else { return nil }
        try source.guarding(value) { () throws(Panic) in try inspector(value) }
        return value
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint() }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len() }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }
}

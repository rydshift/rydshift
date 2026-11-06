/// `inspect`: runs its closure before it gives each item.
public final class InspectIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlace: VecBuffer? { source.inPlace }

    let source: Iter<Item>
    let inspector: (Item) throws(Panic) -> Void
    let remaking: Owning<Item, Void>?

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

    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override public func next() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        try source.guarding(value) { () throws(Panic) in try inspector(value) }
        return value
    }

    override public func nextBack() throws(Panic) -> Item? {
        guard let value = try source.nextBack() else { return nil }
        try source.guarding(value) { () throws(Panic) in try inspector(value) }
        return value
    }

    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try inspector(item)
            return try folder(accumulated, item)
        }
    }
}

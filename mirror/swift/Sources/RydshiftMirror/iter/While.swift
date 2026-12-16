// The adapters that take or skip items while a predicate holds of them.

/// `take_while`: it stops at the first item that fails, and stays stopped.
public final class TakeWhileIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Item>
    var predicate: (Item) throws(Panic) -> Swift.Bool
    var remaking: Owning<Item, Swift.Bool>?
    /// A predicate that tracks its caller, handed where each method calls it.
    var located: ((Item, Location, Location) throws(Panic) -> Swift.Bool)? = nil
    var finished = false

    init(_ source: Iter<Item>, _ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) {
        self.source = source
        self.predicate = predicate
        remaking = nil
    }

    init(_ source: Iter<Item>, _ remaking: Owning<Item, Swift.Bool>) {
        self.source = source
        predicate = { (value: Item) throws(Panic) in try remaking.call(value) }
        self.remaking = remaking
    }

    convenience init(_ source: Iter<Item>, located: @escaping (Item, Location, Location) throws(Panic) -> Swift.Bool) {
        self.init(source, unsited(located))
        self.located = located
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        let predicate = sited(self.predicate, located, at: StdLocations.current.iterators.takeWhileNextCalled)
        guard !finished, let value = try source.next(at: StdLocations.current.iterators.takeWhileNextNext) else { return nil }
        if try guarding(value, { () throws(Panic) in try predicate(value) }) { return value }
        finished = true
        try discard(value)
        return nil
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        finished ? (0, 0) : (0, try source.sizeHint(at: StdLocations.current.iterators.takeWhileSizeHintSizeHint).1)
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let predicate = sited(self.predicate, located, at: StdLocations.current.iterators.takeWhileTryFoldCalled)
        guard !finished else { return .proceed(initial) }
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryFold(initial, at: StdLocations.current.iterators.takeWhileTryFoldTryFold) {
            (accumulated: Accumulated, item: Item) throws(Panic) in
            guard try guarding(item, { () throws(Panic) in try predicate(item) }) else {
                finished = true
                try discard(item)
                return .stop(.proceed(accumulated))
            }
            switch try folder(accumulated, item) {
            case .proceed(let folded): return .proceed(folded)
            case .stop(let stop): return .stop(.stop(stop))
            }
        }
        switch flow {
        case .proceed(let accumulated): return .proceed(accumulated)
        case .stop(let inner): return inner
        }
    }

    /// As Rust's: a `try_fold` that cannot stop, so its predicate is called where `try_fold`
    /// calls it.
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
}

/// `skip_while`: its `next` is the source's `find` of the first item that fails.
public final class SkipWhileIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Item>
    var predicate: (Item) throws(Panic) -> Swift.Bool
    var remaking: Owning<Item, Swift.Bool>?
    /// A predicate that tracks its caller, handed where each method calls it.
    var located: ((Item, Location, Location) throws(Panic) -> Swift.Bool)? = nil
    var skipped = false

    init(_ source: Iter<Item>, _ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) {
        self.source = source
        self.predicate = predicate
        remaking = nil
    }

    init(_ source: Iter<Item>, _ remaking: Owning<Item, Swift.Bool>) {
        self.source = source
        predicate = { (value: Item) throws(Panic) in try remaking.call(value) }
        self.remaking = remaking
    }

    convenience init(_ source: Iter<Item>, located: @escaping (Item, Location, Location) throws(Panic) -> Swift.Bool) {
        self.init(source, unsited(located))
        self.located = located
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        let predicate = sited(self.predicate, located, at: StdLocations.current.iterators.skipWhileNextCalled)
        // As Rust's: the source's `find` of the first item not skipped.
        return try source.find({ (item: Item) throws(Panic) in
            if skipped { return true }
            if try predicate(item) { return false }
            skipped = true
            return true
        }, at: StdLocations.current.iterators.skipWhileNextFind)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint(at: StdLocations.current.iterators.skipWhileSizeHintSizeHint).1) }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        if !skipped {
            guard let first = try next() else { return accumulated }
            accumulated = try folder(accumulated, first)
        }
        return try source.fold(accumulated, at: StdLocations.current.iterators.skipWhileFoldFold, folder)
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        if !skipped {
            guard let first = try next() else { return .proceed(accumulated) }
            switch try folder(accumulated, first) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        return try source.tryFold(accumulated, at: StdLocations.current.iterators.skipWhileTryFoldTryFold, folder)
    }
}

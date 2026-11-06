// The adapters that take or skip items while a predicate holds of them.

/// `take_while`: it stops at the first item that fails, and stays stopped.
public final class TakeWhileIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlace: VecBuffer? { source.inPlace }

    let source: Iter<Item>
    let predicate: (Item) throws(Panic) -> Swift.Bool
    let remaking: Owning<Item, Swift.Bool>?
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

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override public func next() throws(Panic) -> Item? {
        guard !finished, let value = try source.next() else { return nil }
        if try guarding(value, { () throws(Panic) in try predicate(value) }) { return value }
        finished = true
        try discard(value)
        return nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        finished ? (0, 0) : (0, try source.sizeHint().1)
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard !finished else { return .proceed(initial) }
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryFold(initial) {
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
}

/// `skip_while`: its `next` is the source's `find` of the first item that fails.
public final class SkipWhileIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlace: VecBuffer? { source.inPlace }

    let source: Iter<Item>
    let predicate: (Item) throws(Panic) -> Swift.Bool
    let remaking: Owning<Item, Swift.Bool>?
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

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override public func next() throws(Panic) -> Item? {
        try source.find { (item: Item) throws(Panic) in
            if skipped { return true }
            if try predicate(item) { return false }
            skipped = true
            return true
        }
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        if !skipped {
            guard let first = try next() else { return accumulated }
            accumulated = try folder(accumulated, first)
        }
        return try source.fold(accumulated, folder)
    }

    override public func tryFold<Accumulated, Stop>(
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
        return try source.tryFold(accumulated, folder)
    }
}

// The provided consumers of one closure an impl of `Iterator` may write its own of: Rust's
// defaults for an impl of the program's, and what the runtime's consumers ask of an iterator
// before running their own. A holder that owns an iterator of the program's answers from its
// witness, as Rust calls an impl's own wherever the call is made; `&mut I` forwards none of them.

extension IteratorImplWitness {
    /// What `body` gives of `item`, which a panic of `body` drops as it unwinds.
    static func guarding<Result>(_ item: Item, _ body: () throws(Panic) -> Result) throws(Panic) -> Result {
        do {
            return try body()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try _dropItem(item) }
            throw panic
        }
    }

    /// What a `try_fold` that stops at a value gives: the value, where one stopped it.
    static func stoppedAt<Found>(_ flow: Flow<Void, Found>) -> Found? {
        switch flow {
        case .proceed: return nil
        case .stop(let found): return found
        }
    }

    /// Rust's default `try_find`: the first item the predicate's flow goes on with `true` for, each
    /// other dropped, and the one it judges as it panics or stops.
    public static func tryFind<Stop>(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        let flow = try tryFold(iterator, (), { (_: Void, item: Item) throws(Panic) -> Flow<Void, Flow<Item, Stop>> in
            switch try guarding(item, { () throws(Panic) in try predicate(item) }) {
            case .proceed(true):
                return .stop(.proceed(item))
            case .proceed(false):
                try _dropItem(item)
                return .proceed(())
            case .stop(let stop):
                try _dropItem(item)
                return .stop(.stop(stop))
            }
        }, at: StdLocations.current.iterators.iteratorTryFindTryFold)
        switch flow {
        case .proceed: return .proceed(nil)
        case .stop(.proceed(let item)): return .proceed(item)
        case .stop(.stop(let stop)): return .stop(stop)
        }
    }

    /// Rust's default `try_reduce`: `next`, then `try_fold` of the rest from it.
    public static func tryReduce<Stop>(
        _ iterator: MutRef<Value>, _ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        guard let first = try next(iterator) else { return .proceed(nil) }
        switch try tryFold(iterator, first, reducer, at: StdLocations.current.iterators.iteratorTryReduceTryFold) {
        case .proceed(let reduced): return .proceed(reduced)
        case .stop(let stop): return .stop(stop)
        }
    }

    public static func any(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        stoppedAt(try tryFold(iterator, (), { (_: Void, item: Item) throws(Panic) -> Flow<Void, Void> in
            try predicate(item) ? .stop(()) : .proceed(())
        }, at: StdLocations.current.iterators.iteratorAnyTryFold)) != nil
    }

    public static func all(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        stoppedAt(try tryFold(iterator, (), { (_: Void, item: Item) throws(Panic) -> Flow<Void, Void> in
            try predicate(item) ? .proceed(()) : .stop(())
        }, at: StdLocations.current.iterators.iteratorAllTryFold)) == nil
    }

    /// `find`: each item the predicate rejects dropped, and the one it judges as it panics.
    public static func find(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Item?
    {
        stoppedAt(try tryFold(iterator, (), { (_: Void, item: Item) throws(Panic) -> Flow<Void, Item> in
            if try guarding(item, { () throws(Panic) in try predicate(item) }) { return .stop(item) }
            try _dropItem(item)
            return .proceed(())
        }, at: StdLocations.current.iterators.iteratorFindTryFold))
    }

    public static func position(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Swift.UInt?
    {
        let flow = try tryFold(iterator, 0, {
            (index: Swift.UInt, item: Item) throws(Panic) -> Flow<Swift.UInt, Swift.UInt> in
            try predicate(item)
                ? .stop(index)
                : .proceed(try Integer<Swift.UInt>.add(index, 1, at: StdLocations.current.iterators.iteratorPositionAdd))
        }, at: StdLocations.current.iterators.iteratorPositionTryFold)
        guard case .stop(let index) = flow else { return nil }
        return index
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Value>, _ mapper: (Item) throws(Panic) -> Mapped?)
        throws(Panic) -> Mapped?
    {
        stoppedAt(try tryFold(iterator, (), { (_: Void, item: Item) throws(Panic) -> Flow<Void, Mapped> in
            guard let mapped = try mapper(item) else { return .proceed(()) }
            return .stop(mapped)
        }, at: StdLocations.current.iterators.iteratorFindMapTryFold))
    }

    /// `next`, then `fold` of the rest from it, which owns `iterator`: dropped where `next` gives
    /// nothing, and as it panics.
    public static func reduce(_ iterator: Value, _ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic)
        -> Item?
    {
        var held = iterator
        let place = MutRef(get: { held }, set: { (written: Value) in held = written })
        let first: Item?
        do {
            first = try next(place)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try _dropValue(held) }
            throw panic
        }
        guard let first else {
            try _dropValue(held)
            return nil
        }
        return try withoutActuallyEscaping(reducer) {
            (escaped: @escaping (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item in
            try fold(held, first, Owning(escaped, drop: nil), at: StdLocations.current.iterators.iteratorReduceFold)
        }
    }

    /// `compare` of the best so far and the next, which a panic of it drops as it unwinds, the
    /// later first.
    static func weighed(_ best: Item, _ item: Item, _ compare: (Item, Item) throws(Panic) -> Ordering)
        throws(Panic) -> Ordering
    {
        do {
            return try compare(best, item)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try _dropItem(item) }) { () throws(Panic) in
                    try _dropItem(best)
                }
            }
            throw panic
        }
    }

    /// `max_by`, through the impl's `reduce`: of equal items the last, each other dropped.
    public static func maxBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try reduce(iterator, { (best: Item, item: Item) throws(Panic) -> Item in
            let keepsBest = try weighed(best, item, compare) == .Greater
            try _dropItem(keepsBest ? item : best)
            return keepsBest ? best : item
        }, at: StdLocations.current.iterators.iteratorMaxByReduce)
    }

    /// `min_by`, through the impl's `reduce`: of equal items the first, each other dropped.
    public static func minBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try reduce(iterator, { (best: Item, item: Item) throws(Panic) -> Item in
            let keepsBest = try weighed(best, item, compare) != .Greater
            try _dropItem(keepsBest ? item : best)
            return keepsBest ? best : item
        }, at: StdLocations.current.iterators.iteratorMinByReduce)
    }
}

extension Iter {
    /// The impl's own of each provided consumer, where the iterator's holder answers one; a
    /// consumer that gives an optional gives it as the answer held in another.
    func ownTryForEach<Stop>(_ visitor: (Item) throws(Panic) -> Flow<Void, Stop>) throws(Panic) -> Flow<Void, Stop>? {
        if let exchange { return try exchange.ownTryForEach(visitor) }
        return try ownTryForEachImpl(visitor)
    }

    func ownTryFind<Stop>(_ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>) throws(Panic)
        -> Flow<Item?, Stop>?
    {
        if let exchange { return try exchange.ownTryFind(predicate) }
        return try ownTryFindImpl(predicate)
    }

    func ownTryReduce<Stop>(_ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>) throws(Panic)
        -> Flow<Item?, Stop>?
    {
        if let exchange { return try exchange.ownTryReduce(reducer) }
        return try ownTryReduceImpl(reducer)
    }

    func ownAny(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        if let exchange { return try exchange.ownAny(predicate) }
        return try ownAnyImpl(predicate)
    }

    func ownAll(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        if let exchange { return try exchange.ownAll(predicate) }
        return try ownAllImpl(predicate)
    }

    /// The impl's own `any` where the standard library calls it.
    func ownAny(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        if let exchange { return try exchange.ownAny(predicate, at: location) }
        return try ownAnyImpl(predicate, at: location)
    }

    /// The impl's own `find` where the standard library calls it.
    func ownFind(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        if let exchange { return try exchange.ownFind(predicate, at: location) }
        return try ownFindImpl(predicate, at: location)
    }

    /// The impl's own `rfind` where the standard library calls it.
    func ownRfind(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        if let exchange { return try exchange.ownRfind(predicate, at: location) }
        return try ownRfindImpl(predicate, at: location)
    }

    /// The impl's own `all` where the standard library calls it.
    func ownAll(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        if let exchange { return try exchange.ownAll(predicate, at: location) }
        return try ownAllImpl(predicate, at: location)
    }

    func ownFind(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item?? {
        if let exchange { return try exchange.ownFind(predicate) }
        return try ownFindImpl(predicate)
    }

    func ownPosition(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt?? {
        if let exchange { return try exchange.ownPosition(predicate) }
        return try ownPositionImpl(predicate)
    }

    func ownFindMap<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped?? {
        if let exchange { return try exchange.ownFindMap(mapper) }
        return try ownFindMapImpl(mapper)
    }

    /// The impl's own `find_map` where the standard library calls it.
    func ownFindMap<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?, at location: Location) throws(Panic) -> Mapped?? {
        if let exchange { return try exchange.ownFindMap(mapper, at: location) }
        return try ownFindMapImpl(mapper, at: location)
    }

    func ownReduce(_ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item?? {
        if let exchange { return try exchange.ownReduce(reducer) }
        return try ownReduceImpl(reducer)
    }

    /// The impl's own `reduce` where the standard library calls it.
    func ownReduce(_ reducer: (Item, Item) throws(Panic) -> Item, at location: Location) throws(Panic) -> Item?? {
        if let exchange { return try exchange.ownReduce(reducer, at: location) }
        return try ownReduceImpl(reducer, at: location)
    }

    func ownMaxBy(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item?? {
        if let exchange { return try exchange.ownMaxBy(compare) }
        return try ownMaxByImpl(compare)
    }

    func ownMinBy(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item?? {
        if let exchange { return try exchange.ownMinBy(compare) }
        return try ownMinByImpl(compare)
    }
}

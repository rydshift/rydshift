// `try_find` and `try_reduce`: of the runtime's flow, which an impl's own takes, and by what
// their closure gives, an `Option` or a `Result`, which a `ControlFlow` is held as. Each stops at
// the first residual, which it gives back as its own.

extension Iter {
    /// `try_find` of the runtime's flow: the impl's own where it writes one, else the first item
    /// the predicate's flow goes on with `true` for. Each item it does not keep is dropped, and
    /// the one it judges as it panics or stops.
    public func tryFind<Stop>(_ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>) throws(Panic)
        -> Flow<Item?, Stop>
    {
        if let own = try ownTryFind(predicate) { return own }
        let flow = try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Flow<Item, Stop>> in
            switch try guarding(item, { () throws(Panic) in try predicate(item) }) {
            case .proceed(true):
                return .stop(.proceed(item))
            case .proceed(false):
                try discard(item)
                return .proceed(())
            case .stop(let stop):
                try discard(item)
                return .stop(.stop(stop))
            }
        }
        switch flow {
        case .proceed: return .proceed(nil)
        case .stop(.proceed(let item)): return .proceed(item)
        case .stop(.stop(let stop)): return .stop(stop)
        }
    }

    /// `try_reduce` of the runtime's flow: the impl's own where it writes one, else `next`, then
    /// `try_fold` of the rest from it.
    public func tryReduce<Stop>(_ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>) throws(Panic)
        -> Flow<Item?, Stop>
    {
        if let own = try ownTryReduce(reducer) { return own }
        guard let first = try next(at: StdLocations.current.iterators.iteratorTryReduceNext) else { return .proceed(nil) }
        switch try tryFold(first, reducer) {
        case .proceed(let reduced): return .proceed(reduced)
        case .stop(let stop): return .stop(stop)
        }
    }

    /// `try_find` whose predicate gives an `Option`: the first item it holds of, nothing at a
    /// `None`.
    public func tryFindOption(_ predicate: (Item) throws(Panic) -> Swift.Bool?) throws(Panic) -> Item?? {
        let flow = try tryFind { (item: Item) throws(Panic) -> Flow<Swift.Bool, Void> in
            guard let holds = try predicate(item) else { return .stop(()) }
            return .proceed(holds)
        }
        switch flow {
        case .proceed(let found): return .some(found)
        case .stop: return nil
        }
    }

    /// `try_find` whose predicate gives a `Result`: the first item it holds of, the first `Err`.
    public func tryFindResult<Failure>(_ predicate: (Item) throws(Panic) -> RustResult<Swift.Bool, Failure>)
        throws(Panic) -> RustResult<Item?, Failure>
    {
        let flow = try tryFind { (item: Item) throws(Panic) -> Flow<Swift.Bool, Failure> in
            switch try predicate(item) {
            case .ok(let holds): return .proceed(holds)
            case .err(let failure): return .stop(failure)
            }
        }
        switch flow {
        case .proceed(let found): return .ok(found)
        case .stop(let failure): return .err(failure)
        }
    }

    /// `try_reduce` whose reducer gives an `Option`: the items reduced, nothing at a `None`.
    public func tryReduceOption(_ reducer: (Item, Item) throws(Panic) -> Item?) throws(Panic) -> Item?? {
        let flow = try tryReduce { (accumulated: Item, item: Item) throws(Panic) -> Flow<Item, Void> in
            guard let reduced = try reducer(accumulated, item) else { return .stop(()) }
            return .proceed(reduced)
        }
        switch flow {
        case .proceed(let reduced): return .some(reduced)
        case .stop: return nil
        }
    }

    /// `try_reduce` whose reducer gives a `Result`: the items reduced, the first `Err`.
    public func tryReduceResult<Failure>(_ reducer: (Item, Item) throws(Panic) -> RustResult<Item, Failure>)
        throws(Panic) -> RustResult<Item?, Failure>
    {
        let flow = try tryReduce { (accumulated: Item, item: Item) throws(Panic) -> Flow<Item, Failure> in
            switch try reducer(accumulated, item) {
            case .ok(let reduced): return .proceed(reduced)
            case .err(let failure): return .stop(failure)
            }
        }
        switch flow {
        case .proceed(let reduced): return .ok(reduced)
        case .stop(let failure): return .err(failure)
        }
    }
}

// `try_find` and `try_reduce`, by what their closure gives: an `Option` or a `Result`, which a
// `ControlFlow` is held as. Each stops at the first residual, which it gives back as its own.

extension Iter {
    /// `try_find` whose predicate gives an `Option`: the first item it holds of, nothing at a
    /// `None`. Each item it does not keep is dropped, and the one it judges as it panics.
    public func tryFindOption(_ predicate: (Item) throws(Panic) -> Swift.Bool?) throws(Panic) -> Item?? {
        let flow = try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Item?> in
            switch try guarding(item, { () throws(Panic) in try predicate(item) }) {
            case .some(true):
                return .stop(item)
            case .some(false):
                try discard(item)
                return .proceed(())
            case .none:
                try discard(item)
                return .stop(nil)
            }
        }
        switch flow {
        case .proceed: return .some(nil)
        case .stop(.some(let item)): return .some(.some(item))
        case .stop(.none): return nil
        }
    }

    /// `try_find` whose predicate gives a `Result`: the first item it holds of, the first `Err`.
    public func tryFindResult<Failure>(_ predicate: (Item) throws(Panic) -> RustResult<Swift.Bool, Failure>)
        throws(Panic) -> RustResult<Item?, Failure>
    {
        let flow = try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, RustResult<Item?, Failure>> in
            switch try guarding(item, { () throws(Panic) in try predicate(item) }) {
            case .ok(true):
                return .stop(.ok(item))
            case .ok(false):
                try discard(item)
                return .proceed(())
            case .err(let failure):
                try discard(item)
                return .stop(.err(failure))
            }
        }
        switch flow {
        case .proceed: return .ok(nil)
        case .stop(let found): return found
        }
    }

    /// `try_reduce` whose reducer gives an `Option`: the items reduced, nothing at a `None`.
    public func tryReduceOption(_ reducer: (Item, Item) throws(Panic) -> Item?) throws(Panic) -> Item?? {
        guard let first = try next() else { return .some(nil) }
        let flow = try tryFold(first) { (accumulated: Item, item: Item) throws(Panic) -> Flow<Item, Void> in
            guard let reduced = try reducer(accumulated, item) else { return .stop(()) }
            return .proceed(reduced)
        }
        switch flow {
        case .proceed(let reduced): return .some(.some(reduced))
        case .stop: return nil
        }
    }

    /// `try_reduce` whose reducer gives a `Result`: the items reduced, the first `Err`.
    public func tryReduceResult<Failure>(_ reducer: (Item, Item) throws(Panic) -> RustResult<Item, Failure>)
        throws(Panic) -> RustResult<Item?, Failure>
    {
        guard let first = try next() else { return .ok(nil) }
        let flow = try tryFold(first) { (accumulated: Item, item: Item) throws(Panic) -> Flow<Item, Failure> in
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

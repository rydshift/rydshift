// The methods of `Iterator` that consume what it gives, each as Rust's default writes it, over
// the methods an iterator may override.

extension Iter {
    public func reduce(_ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item? {
        if case .some(let own) = try ownReduce(reducer) { return own }
        guard let first = try next(at: StdLocations.current.iterators.iteratorReduceNext) else { return nil }
        return try fold(first, at: StdLocations.current.iterators.iteratorReduceFold, reducer)
    }

    /// `reduce` where the standard library calls it, which an impl's own that tracks its caller
    /// reports.
    public func reduce(_ reducer: (Item, Item) throws(Panic) -> Item, at location: Location) throws(Panic) -> Item? {
        if case .some(let own) = try ownReduce(reducer, at: location) { return own }
        guard let first = try next(at: StdLocations.current.iterators.iteratorReduceNext) else { return nil }
        return try fold(first, at: StdLocations.current.iterators.iteratorReduceFold, reducer)
    }

    /// What a `try_fold` that stops at an item gives: the item, where one stopped it.
    func stopped<Found>(_ flow: Flow<Void, Found>) -> Found? {
        switch flow {
        case .proceed: return nil
        case .stop(let found): return found
        }
    }

    public func all(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        if let own = try ownAll(predicate) { return own }
        return stopped(try tryFold((), at: StdLocations.current.iterators.iteratorAllTryFold) {
            (_: Void, item: Item) throws(Panic) -> Flow<Void, Void> in
            try predicate(item) ? .proceed(()) : .stop(())
        }) == nil
    }

    /// `all` where the standard library calls it, which an impl's own that tracks its caller
    /// reports.
    public func all(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
        if let own = try ownAll(predicate, at: location) { return own }
        return try all(predicate)
    }

    /// `any` where the standard library calls it, which an impl's own that tracks its caller
    /// reports.
    public func any(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
        if let own = try ownAny(predicate, at: location) { return own }
        return try any(predicate)
    }

    public func any(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        if let own = try ownAny(predicate) { return own }
        return stopped(try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Void> in
            try predicate(item) ? .stop(()) : .proceed(())
        }) != nil
    }

    /// `find` where the standard library calls it, which an impl's own that tracks its caller
    /// reports.
    public func find(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item? {
        if case .some(let own) = try ownFind(predicate, at: location) { return own }
        return try defaultFind(predicate)
    }

    /// `rfind` where the standard library calls it: the impl's own where it writes one.
    public func rfind(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item? {
        if case .some(let own) = try ownRfind(predicate, at: location) { return own }
        return try rfind(predicate)
    }

    /// `find`: each item the predicate rejects dropped.
    public func find(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        if case .some(let own) = try ownFind(predicate) { return own }
        return try defaultFind(predicate)
    }

    /// Rust's default `find`, a `try_fold`.
    func defaultFind(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        stopped(try tryFold((), at: StdLocations.current.iterators.iteratorFindTryFold) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Item> in
            try kept(item, predicate) ? .stop(item) : .proceed(())
        })
    }

    public func rfind(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        stopped(try tryRfold((), at: StdLocations.current.iterators.iteratorRfindTryRfold) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Item> in
            try kept(item, predicate) ? .stop(item) : .proceed(())
        })
    }

    public func findMap<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped? {
        if case .some(let own) = try ownFindMap(mapper) { return own }
        return try defaultFindMap(mapper)
    }

    /// `find_map` where the standard library calls it: the impl's own where it writes one.
    public func findMap<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?, at location: Location) throws(Panic) -> Mapped? {
        if case .some(let own) = try ownFindMap(mapper, at: location) { return own }
        return try defaultFindMap(mapper)
    }

    /// Rust's default `find_map`, a `try_fold`.
    func defaultFindMap<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped? {
        stopped(try tryFold((), at: StdLocations.current.iterators.iteratorFindMapTryFold) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Mapped> in
            guard let mapped = try mapper(item) else { return .proceed(()) }
            return .stop(mapped)
        })
    }

    public func position(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        if case .some(let own) = try ownPosition(predicate) { return own }
        let flow = try tryFold(0) { (index: Swift.UInt, item: Item) throws(Panic) -> Flow<Swift.UInt, Swift.UInt> in
            try predicate(item) ? .stop(index) : .proceed(try Integer<Swift.UInt>.add(
                index, 1, at: StdLocations.current.iterators.iteratorPositionAdd))
        }
        guard case .stop(let index) = flow else { return nil }
        return index
    }

    /// As Rust's: counted down from the length, from the back.
    public func rposition(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        let flow = try tryRfold(try len(at: StdLocations.current.iterators.iteratorRpositionLen), at: StdLocations.current.iterators.iteratorRpositionTryRfold) {
            (index: Swift.UInt, item: Item) throws(Panic) -> Flow<Swift.UInt, Swift.UInt> in
            let position = index - 1
            return try predicate(item) ? .stop(position) : .proceed(position)
        }
        guard case .stop(let index) = flow else { return nil }
        return index
    }

    /// `compare` of the best so far and the next, which `cmp::max_by` and `min_by` hold as their
    /// parameters: a panic drops them as it unwinds, the later first.
    func weighed(_ best: Item, _ item: Item, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Ordering
    {
        do {
            return try compare(best, item)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try discard(item) }) { () throws(Panic) in
                    try discard(best)
                }
            }
            throw panic
        }
    }

    /// The one of `best` and `item` `chosen` says, the other dropped.
    func chosen(_ best: Item, _ item: Item, keepsBest: Swift.Bool) throws(Panic) -> Item {
        try discard(keepsBest ? item : best)
        return keepsBest ? best : item
    }

    /// `max_by`: of equal items, the last; each other dropped.
    public func maxBy(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        if case .some(let own) = try ownMaxBy(compare) { return own }
        return try reduce({ (best: Item, item: Item) throws(Panic) in
            try chosen(best, item, keepsBest: try weighed(best, item, compare) == .Greater)
        }, at: StdLocations.current.iterators.iteratorMaxByReduce)
    }

    /// `min_by`: of equal items, the first; each other dropped.
    public func minBy(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        if case .some(let own) = try ownMinBy(compare) { return own }
        return try reduce({ (best: Item, item: Item) throws(Panic) in
            try chosen(best, item, keepsBest: try weighed(best, item, compare) != .Greater)
        }, at: StdLocations.current.iterators.iteratorMinByReduce)
    }

    /// `reduce(Ord::max)`, by the impl's own `max` or Rust's default.
    public func max<Compared: OrdWitness>(_ compared: Compared.Type) throws(Panic) -> Item?
    where Compared.Value == Item {
        try reduce({ (best: Item, item: Item) throws(Panic) in try Compared.max(best, item) }, at: StdLocations.current.iterators.iteratorMaxReduce)
    }

    public func min<Compared: OrdWitness>(_ compared: Compared.Type) throws(Panic) -> Item?
    where Compared.Value == Item {
        try reduce({ (best: Item, item: Item) throws(Panic) in try Compared.min(best, item) }, at: StdLocations.current.iterators.iteratorMinReduce)
    }

    /// `max` of items with glue: `Ord::max` drops the one it does not give, as Rust's takes both.
    public func maxDropping<Compared: OrdWitness, Glue: DropGlue>(
        _ compared: Compared.Type, _ glue: Glue.Type
    ) throws(Panic) -> Item? where Compared.Value == Item, Glue.Value == Item {
        try reduce({ (best: Item, item: Item) throws(Panic) in
            try Compared.maxDropping(best, item, glue)
        }, at: StdLocations.current.iterators.iteratorMaxReduce)
    }

    /// `min` of items with glue: `Ord::min` drops the one it does not give.
    public func minDropping<Compared: OrdWitness, Glue: DropGlue>(
        _ compared: Compared.Type, _ glue: Glue.Type
    ) throws(Panic) -> Item? where Compared.Value == Item, Glue.Value == Item {
        try reduce({ (best: Item, item: Item) throws(Panic) in
            try Compared.minDropping(best, item, glue)
        }, at: StdLocations.current.iterators.iteratorMinReduce)
    }

    /// `max_by_key`: `max` of each item beside its key, Rust's `KeyAndValue`, which keeps the best
    /// so far unless the next one's key is not `lt` its own. `dropKey` drops a key, where keys
    /// have a destructor.
    public func maxByKey<Compared: OrdWitness>(
        _ key: (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type,
        _ dropKey: ((Compared.Value) throws(Panic) -> Void)? = nil,
        _ dropKeyer: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Item? {
        try bestByKey(key, dropKey, dropKeyer) {
            (best: Compared.Value, next: Compared.Value) throws(Panic) in
            try Compared.Comparing.lt(next, best, at: StdLocations.current.library.iteratorMaxByKeyCompare)
        }
    }

    /// `min_by_key`: `min` of each item beside its key, which keeps the best so far unless the
    /// next one's key is `lt` its own.
    public func minByKey<Compared: OrdWitness>(
        _ key: (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type,
        _ dropKey: ((Compared.Value) throws(Panic) -> Void)? = nil,
        _ dropKeyer: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Item? {
        try bestByKey(key, dropKey, dropKeyer) { (best: Compared.Value, next: Compared.Value) throws(Panic) in
            !(try Compared.Comparing.lt(
                next, best, at: StdLocations.current.library.iteratorMinByKeyCompare))
        }
    }

    /// `map(key).max()` or `.min()` over Rust's `KeyAndValue`: the first item beside its key, then
    /// `Ord::max` or `Ord::min` of the best so far and each next one, as `keepsBest` judges their
    /// keys. A pair drops its key, then its item: the one not kept once it is judged, both as the
    /// judgement or the next key panics. `dropKeyer` drops the closure before the final key.
    func bestByKey<Key>(
        _ key: (Item) throws(Panic) -> Key, _ dropKey: ((Key) throws(Panic) -> Void)?,
        _ dropKeyer: (() throws(Panic) -> Void)?,
        _ keepsBest: (Key, Key) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Item? {
        func dropPair(_ pair: (Key, Item)) throws(Panic) {
            try Panics.withCleanup({ () throws(Panic) in try dropKey?(pair.0) }) { () throws(Panic) in
                try discard(pair.1)
            }
        }
        func keyed(_ item: Item) throws(Panic) -> (Key, Item) {
            (try guarding(item) { () throws(Panic) in try key(item) }, item)
        }
        // Rust's maps the source by the key: its first item is the map's `next`.
        guard let first = try next(at: StdLocations.current.iterators.mapNextNext) else {
            try dropKeyer?()
            return nil
        }
        let best: (Key, Item)
        do throws(Panic) {
            best = try fold(try keyed(first)) { (best: (Key, Item), item: Item) throws(Panic) -> (Key, Item) in
            let next: (Key, Item)
            do throws(Panic) {
                next = try keyed(item)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try dropPair(best) }
                throw panic
            }
            let keeps: Swift.Bool
            do throws(Panic) {
                keeps = try keepsBest(best.0, next.0)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in
                    try Panics.withCleanup({ () throws(Panic) in try dropPair(next) }) { () throws(Panic) in
                        try dropPair(best)
                    }
                }
                throw panic
            }
            let (kept, other) = keeps ? (best, next) : (next, best)
            do throws(Panic) {
                try dropPair(other)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try dropPair(kept) }
                throw panic
            }
            return kept
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropKeyer?() }
            throw panic
        }
        do throws(Panic) {
            try dropKeyer?()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropPair(best) }
            throw panic
        }
        do throws(Panic) {
            try dropKey?(best.0)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try discard(best.1) }
            throw panic
        }
        return best.1
    }

    /// `partition` into two vectors: those `predicate` holds of, then the rest.
    /// A panic of `predicate` drops the item it judges, then what the iterator still holds, then
    /// what each vector holds, the second first, as Rust's `fold` and locals unwind.
    public func partition(_ predicate: (Item) throws(Panic) -> Swift.Bool, _ growth: VecGrowth)
        throws(Panic) -> (Vec<Item>, Vec<Item>)
    {
        let accepted = Vec<Item>(growth: growth)
        let rejected = Vec<Item>(growth: growth)
        do throws(Panic) {
            // Rust's `partition` folds, whatever `for_each` the impl writes.
            try fold((), at: StdLocations.current.iterators.iteratorPartitionFold) { (_: Void, item: Item) throws(Panic) in
                let side = try guarding(item, { () throws(Panic) in try predicate(item) }) ? accepted : rejected
                try guarding(item) { () throws(Panic) in try side.growOne() }
                side.elements.append(item)
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try drop() }) { () throws(Panic) in
                    guard let dropItem else { return }
                    try Panics.withCleanup({ () throws(Panic) in try Panics.dropAll(rejected.elements, dropItem) }) {
                        () throws(Panic) in try Panics.dropAll(accepted.elements, dropItem)
                    }
                }
            }
            throw panic
        }
        return (accepted, rejected)
    }

    /// `unzip` into two vectors, which reserve for the hint's lower bound first, and each push
    /// what it is given.
    public func unzip<Left, Right>(_ leftGrowth: VecGrowth, _ rightGrowth: VecGrowth) throws(Panic)
        -> (Vec<Left>, Vec<Right>) where Item == (Left, Right)
    {
        let left = Vec<Left>(growth: leftGrowth)
        let right = Vec<Right>(growth: rightGrowth)
        let (lower, _) = try sizeHint(at: StdLocations.current.iterators.tupleExtendSizeHint)
        if lower > 0 {
            try left.reserve(lower)
            try right.reserve(lower)
        }
        try forEach({ (pair: (Left, Right)) throws(Panic) in
            try left.push(pair.0)
            try right.push(pair.1)
        }, at: StdLocations.current.iterators.tupleExtendForEach)
        return (left, right)
    }

    /// `try_fold` whose closure gives an `Option`: it stops at the first `None`.
    public func tryFoldOption<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated?
    ) throws(Panic) -> Accumulated? {
        let flow = try tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Void> in
            guard let folded = try folder(accumulated, item) else { return .stop(()) }
            return .proceed(folded)
        }
        guard case .proceed(let accumulated) = flow else { return nil }
        return accumulated
    }

    /// `try_fold` whose closure gives a `Result`: it stops at the first `Err`.
    public func tryFoldResult<Accumulated, Failure>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> RustResult<Accumulated, Failure>
    ) throws(Panic) -> RustResult<Accumulated, Failure> {
        let flow = try tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Failure> in
            switch try folder(accumulated, item) {
            case .ok(let folded): return .proceed(folded)
            case .err(let failure): return .stop(failure)
            }
        }
        switch flow {
        case .proceed(let accumulated): return .ok(accumulated)
        case .stop(let failure): return .err(failure)
        }
    }

    /// `try_rfold` whose closure gives an `Option`: it stops at the first `None`.
    public func tryRfoldOption<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated?
    ) throws(Panic) -> Accumulated? {
        let flow = try tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Void> in
            guard let folded = try folder(accumulated, item) else { return .stop(()) }
            return .proceed(folded)
        }
        guard case .proceed(let accumulated) = flow else { return nil }
        return accumulated
    }

    /// `try_rfold` whose closure gives a `Result`: it stops at the first `Err`.
    public func tryRfoldResult<Accumulated, Failure>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> RustResult<Accumulated, Failure>
    ) throws(Panic) -> RustResult<Accumulated, Failure> {
        let flow = try tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Failure> in
            switch try folder(accumulated, item) {
            case .ok(let folded): return .proceed(folded)
            case .err(let failure): return .stop(failure)
            }
        }
        switch flow {
        case .proceed(let accumulated): return .ok(accumulated)
        case .stop(let failure): return .err(failure)
        }
    }

    /// `try_for_each` into an `Option`: the impl's own where it writes one, which takes the
    /// runtime's flow.
    public func tryForEachOption(_ visitor: (Item) throws(Panic) -> Void?) throws(Panic) -> Void? {
        let own = try ownTryForEach { (item: Item) throws(Panic) -> Flow<Void, Void> in
            try visitor(item) == nil ? .stop(()) : .proceed(())
        }
        switch own {
        case .some(.proceed): return ()
        case .some(.stop): return nil
        case .none: return try tryFoldOption(()) { (_: Void, item: Item) throws(Panic) in try visitor(item) }
        }
    }

    /// `try_for_each` into a `Result`: the impl's own where it writes one.
    public func tryForEachResult<Failure>(_ visitor: (Item) throws(Panic) -> RustResult<Void, Failure>)
        throws(Panic) -> RustResult<Void, Failure>
    {
        let own = try ownTryForEach { (item: Item) throws(Panic) -> Flow<Void, Failure> in
            switch try visitor(item) {
            case .ok: return .proceed(())
            case .err(let failure): return .stop(failure)
            }
        }
        switch own {
        case .some(.proceed): return .ok(())
        case .some(.stop(let failure)): return .err(failure)
        case .none: return try tryFoldResult(()) { (_: Void, item: Item) throws(Panic) in try visitor(item) }
        }
    }

    /// `is_sorted_by`: whether `ordered` holds of each item and the one after it. The item it
    /// holds as `last` is dropped as the next replaces it, and once it ends; one that is out of
    /// order is dropped there.
    public func isSortedBy(_ ordered: (Item, Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard var last = try next(at: StdLocations.current.iterators.iteratorIsSortedByNext) else { return true }
        return try Panics.withCleanup({ () throws(Panic) in
            try all({ (current: Item) throws(Panic) in
                guard try kept(current, { (current: Item) throws(Panic) in try ordered(last, current) }) else {
                    return false
                }
                let previous = last
                last = current
                try discard(previous)
                return true
            }, at: StdLocations.current.iterators.iteratorIsSortedByAll)
        }) { () throws(Panic) in try discard(last) }
    }

    /// `is_sorted`: each item `<=` the one after it.
    public func isSorted<Compared: PartialOrdWitness>(_ compared: Compared.Type) throws(Panic) -> Swift.Bool
    where Compared.Value == Item, Compared.Other == Item {
        try isSortedBy { (last: Item, current: Item) throws(Panic) in
            try Compared.le(
                last, current, at: StdLocations.current.iterators.iteratorIsSortedCompare)
        }
    }

    /// `is_sorted_by_key`: `is_sorted` of the keys, each dropped by `dropKey` where the check
    /// lets go of it, where keys have a destructor.
    public func isSortedByKey<Compared: PartialOrdWitness>(
        _ key: @escaping (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type,
        _ dropKey: ((Compared.Value) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Swift.Bool where Compared.Other == Compared.Value {
        let keys = map(key)
        if let dropKey { keys.dropItem = dropKey }
        return try keys.isSorted(compared)
    }
}

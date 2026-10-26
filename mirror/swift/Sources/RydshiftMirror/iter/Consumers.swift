// The methods of `Iterator` that consume what it gives, each as Rust's default writes it, over
// the methods an iterator may override.

extension Iter {
    public func forEach(_ visitor: (Item) throws(Panic) -> Void) throws(Panic) {
        try fold(()) { (_: Void, item: Item) throws(Panic) in try visitor(item) }
    }

    public func reduce(_ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item? {
        guard let first = try next() else { return nil }
        return try fold(first, reducer)
    }

    /// What a `try_fold` that stops at an item gives: the item, where one stopped it.
    func stopped<Found>(_ flow: Flow<Void, Found>) -> Found? {
        switch flow {
        case .proceed: return nil
        case .stop(let found): return found
        }
    }

    public func all(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        stopped(try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Void> in
            try predicate(item) ? .proceed(()) : .stop(())
        }) == nil
    }

    public func any(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        stopped(try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Void> in
            try predicate(item) ? .stop(()) : .proceed(())
        }) != nil
    }

    public func find(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        stopped(try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Item> in
            try predicate(item) ? .stop(item) : .proceed(())
        })
    }

    public func rfind(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        stopped(try tryRfold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Item> in
            try predicate(item) ? .stop(item) : .proceed(())
        })
    }

    public func findMap<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped? {
        stopped(try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Mapped> in
            guard let mapped = try mapper(item) else { return .proceed(()) }
            return .stop(mapped)
        })
    }

    public func position(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        let flow = try tryFold(0) { (index: Swift.UInt, item: Item) throws(Panic) -> Flow<Swift.UInt, Swift.UInt> in
            try predicate(item) ? .stop(index) : .proceed(try Integer<Swift.UInt>.add(index, 1))
        }
        guard case .stop(let index) = flow else { return nil }
        return index
    }

    /// As Rust's: counted down from the length, from the back.
    public func rposition(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        let flow = try tryRfold(try len()) { (index: Swift.UInt, item: Item) throws(Panic) -> Flow<Swift.UInt, Swift.UInt> in
            let position = index - 1
            return try predicate(item) ? .stop(position) : .proceed(position)
        }
        guard case .stop(let index) = flow else { return nil }
        return index
    }

    /// `max_by`: of equal items, the last.
    public func maxBy(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        try reduce { (best: Item, item: Item) throws(Panic) in try compare(best, item) == .Greater ? best : item }
    }

    /// `min_by`: of equal items, the first.
    public func minBy(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        try reduce { (best: Item, item: Item) throws(Panic) in try compare(best, item) == .Greater ? item : best }
    }

    /// `reduce(Ord::max)`, by the impl's own `max` or Rust's default.
    public func max<Compared: OrdWitness>(_ compared: Compared.Type) throws(Panic) -> Item?
    where Compared.Value == Item {
        try reduce { (best: Item, item: Item) throws(Panic) in try Compared.max(best, item) }
    }

    public func min<Compared: OrdWitness>(_ compared: Compared.Type) throws(Panic) -> Item?
    where Compared.Value == Item {
        try reduce { (best: Item, item: Item) throws(Panic) in try Compared.min(best, item) }
    }

    /// `max_by_key`: `max` of each item beside its key, which compares by the key's `<`.
    public func maxByKey<Compared: OrdWitness>(
        _ key: @escaping (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type
    ) throws(Panic) -> Item? {
        let keyed = map { (item: Item) throws(Panic) in (try key(item), item) }
        return try keyed.reduce { (best: (Compared.Value, Item), item: (Compared.Value, Item)) throws(Panic) in
            try Compared.Comparing.lt(item.0, best.0) ? best : item
        }?.1
    }

    public func minByKey<Compared: OrdWitness>(
        _ key: @escaping (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type
    ) throws(Panic) -> Item? {
        let keyed = map { (item: Item) throws(Panic) in (try key(item), item) }
        return try keyed.reduce { (best: (Compared.Value, Item), item: (Compared.Value, Item)) throws(Panic) in
            try Compared.Comparing.lt(item.0, best.0) ? item : best
        }?.1
    }

    /// `partition` into two vectors: those `predicate` holds of, then the rest.
    public func partition(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> (Vec<Item>, Vec<Item>) {
        let accepted = Vec<Item>()
        let rejected = Vec<Item>()
        try forEach { (item: Item) throws(Panic) in
            if try predicate(item) { accepted.push(item) } else { rejected.push(item) }
        }
        return (accepted, rejected)
    }

    /// `unzip` into two vectors, which reserve for the hint first.
    public func unzip<Left, Right>() throws(Panic) -> (Vec<Left>, Vec<Right>) where Item == (Left, Right) {
        let left = Vec<Left>()
        let right = Vec<Right>()
        _ = try sizeHint()
        try forEach { (pair: (Left, Right)) throws(Panic) in
            left.push(pair.0)
            right.push(pair.1)
        }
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

    public func tryForEachOption(_ visitor: (Item) throws(Panic) -> Void?) throws(Panic) -> Void? {
        try tryFoldOption(()) { (_: Void, item: Item) throws(Panic) in try visitor(item) }
    }

    public func tryForEachResult<Failure>(_ visitor: (Item) throws(Panic) -> RustResult<Void, Failure>)
        throws(Panic) -> RustResult<Void, Failure>
    {
        try tryFoldResult(()) { (_: Void, item: Item) throws(Panic) in try visitor(item) }
    }

    /// `is_sorted_by`: whether `ordered` holds of each item and the one after it.
    public func isSortedBy(_ ordered: (Item, Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard var last = try next() else { return true }
        return try all { (current: Item) throws(Panic) in
            if !(try ordered(last, current)) { return false }
            last = current
            return true
        }
    }

    /// `is_sorted`: each item `<=` the one after it.
    public func isSorted<Compared: PartialOrdWitness>(_ compared: Compared.Type) throws(Panic) -> Swift.Bool
    where Compared.Value == Item, Compared.Other == Item {
        try isSortedBy { (last: Item, current: Item) throws(Panic) in try Compared.le(last, current) }
    }

    public func isSortedByKey<Compared: PartialOrdWitness>(
        _ key: @escaping (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Other == Compared.Value {
        try map(key).isSorted(compared)
    }
}

/// `Peekable`: the item `peek` took from the source, which `next` gives before the source's.
public final class Peekable<Item>: Iter<Item> {
    var source: Iter<Item>
    /// What was peeked at: none where nothing was, and none inside where the source had ended.
    var peeked: Item??

    init(_ source: Iter<Item>) {
        self.source = source
    }

    /// The drop: the source, then what it peeked at, as Rust's fields drop.
    override func dropImpl() throws(Panic) {
        let held = peeked
        peeked = nil
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if case .some(.some(let item)) = held { try discard(item) }
        }
    }

    public func peek() throws(Panic) -> Item? {
        if let held = peeked { return held }
        let value = try source.next(at: StdLocations.current.iterators.peekablePeekNext)
        peeked = .some(value)
        return value
    }

    /// `peek`, as the place of what it peeks at, which the iterator holds.
    public func peekPlaced() throws(Panic) -> MutRef<Item>? {
        guard let held = try peek() else { return nil }
        return RawPointers.fixed(held, at: PlaceAddress(self))
    }

    /// `peek_mut`: a mutable reference to what it peeks at, which it takes where it holds none.
    public func peekMut() throws(Panic) -> MutRef<Item>? {
        if peeked == nil {
            peeked = .some(try source.next(at: StdLocations.current.iterators.peekablePeekMutNext))
        }
        guard case .some(.some(let held)) = peeked else { return nil }
        var current = held
        return MutRef(get: { current }, set: { (written: Item) in
            current = written
            self.peeked = .some(written)
        }).placed(at: PlaceAddress(self))
    }

    /// What was peeked at, which it no longer holds.
    private func taken() -> Item?? {
        let held = peeked
        peeked = nil
        return held
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let held = taken() else { return try source.next(at: StdLocations.current.iterators.peekableNextNext) }
        return held
    }

    /// The next item where `predicate` holds of it, which is put back otherwise.
    public func nextIf(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        let value = try next()
        if let matched = value, try guarding(matched, { () throws(Panic) in try predicate(matched) }) {
            return matched
        }
        peeked = .some(value)
        return nil
    }

    /// The next item where it equals `expected`, by `Compared`.
    public func nextIfEq<Compared: PartialEqWitness>(_ expected: Compared.Other, _ compared: Compared.Type)
        throws(Panic) -> Item? where Compared.Value == Item
    {
        try nextIf { (next: Item) throws(Panic) in
            try Compared.eq(next, expected, at: StdLocations.current.iterators.peekableNextIfEq)
        }
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        switch taken() {
        case .some(.none): return 0
        // The item it peeked at is dropped once the source is counted, as Rust's `match` drops it.
        case .some(.some(let held)):
            return try discarding(held) { () throws(Panic) in try Integer<Swift.UInt>.add(
                1, try source.count(at: StdLocations.current.iterators.peekableCountPeeked),
                at: StdLocations.current.iterators.peekableCountAdd) }
        case .none: return try source.count(at: StdLocations.current.iterators.peekableCountSource)
        }
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        switch taken() {
        case .some(.none): return nil
        case .some(.some(let held)):
            if index == 0 { return held }
            return try discarding(held) { () throws(Panic) in try source.nth(index - 1, at: StdLocations.current.iterators.peekableNthNthIter2) }
        case .none: return try source.nth(index, at: StdLocations.current.iterators.peekableNthNthIter1)
        }
    }

    override func lastImpl() throws(Panic) -> Item? {
        let held: Item?
        switch taken() {
        case .some(.none): return nil
        case .some(.some(let value)): held = value
        case .none: held = nil
        }
        // `iter.last().or(peeked)`: what it peeked at is dropped where the source has a last.
        let last: Item?
        if let held {
            last = try guarding(held) { () throws(Panic) in
                try source.last(at: StdLocations.current.iterators.peekableLastSource)
            }
        } else {
            last = try source.last(at: StdLocations.current.iterators.peekableLastSource)
        }
        guard let last else { return held }
        if let held { try discard(held) }
        return last
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let held: Swift.UInt
        switch peeked {
        case .some(.none): return (0, 0)
        case .some(.some): held = 1
        case .none: held = 0
        }
        let (lower, upper) = try source.sizeHint(at: StdLocations.current.iterators.peekableSizeHintSizeHint)
        return (saturatingAdd(lower, held), upper.flatMap { (bound: Swift.UInt) in checkedAdd(bound, held) })
    }

    override var trustedLenImpl: Swift.Bool { source.trustedLen }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        switch taken() {
        case .some(.none): return .proceed(accumulated)
        case .some(.some(let held)):
            switch try folder(accumulated, held) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        case .none: break
        }
        return try source.tryFold(accumulated, at: StdLocations.current.iterators.peekableTryFoldTryFold, folder)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        switch peeked {
        case .some(.none): return accumulated
        case .some(.some(let held)): accumulated = try folder(accumulated, held)
        case .none: break
        }
        return try source.fold(accumulated, at: StdLocations.current.iterators.peekableFoldFold, folder)
    }

    /// As Rust's: the peeked item comes last from the back, and once it is given the end it
    /// stands for stays.
    override func nextBackImpl() throws(Panic) -> Item? {
        switch peeked {
        case .some(.some(let held)):
            if let value = try source.nextBack(at: StdLocations.current.iterators.peekableNextBackNextBackIter2) { return value }
            peeked = .some(nil)
            return held
        case .some(.none): return nil
        case .none: return try source.nextBack(at: StdLocations.current.iterators.peekableNextBackNextBackIter1)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        switch taken() {
        case .some(.none): return .proceed(initial)
        case .some(.some(let held)):
            switch try source.tryRfold(initial, at: StdLocations.current.iterators.peekableTryRfoldTryRfoldIter2, folder) {
            case .proceed(let accumulated): return try folder(accumulated, held)
            case .stop(let stop):
                peeked = .some(held)
                return .stop(stop)
            }
        case .none: return try source.tryRfold(initial, at: StdLocations.current.iterators.peekableTryRfoldTryRfoldIter1, folder)
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        switch peeked {
        case .some(.none): return initial
        case .some(.some(let held)): return try folder(try source.rfold(initial, at: StdLocations.current.iterators.peekableRfoldRfoldIter2, folder), held)
        case .none: return try source.rfold(initial, at: StdLocations.current.iterators.peekableRfoldRfoldIter1, folder)
        }
    }
}

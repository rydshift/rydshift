// `DoubleEndedIterator` as a witness, Rust's defaults of an impl of the program's, the standard
// library's impl of it for its own iterators, and the double-ended iterator a bound hands in
// that an adapter of the standard library owns.

/// `DoubleEndedIterator` of `Value`, beside `Bound0`, its impl of `Iterator`, which
/// `DoubleEndedProvidedWitness` declares. A method the impl writes is its own, and any other
/// Rust's default.
public protocol DoubleEndedIteratorWitness: DoubleEndedProvidedWitness {
    static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> Bound0.Item?
    static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item?
    static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>
    ) throws(Panic) -> Accumulated
    static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop>
    /// `try_rfold` where the standard library calls it, which an impl's own that tracks its caller
    /// reports, as are the three after it.
    static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop>
    static func nextBack(_ iterator: MutRef<Value>, at location: Location) throws(Panic) -> Bound0.Item?
    static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt, at location: Location) throws(Panic) -> Bound0.Item?
    static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>,
        at location: Location
    ) throws(Panic) -> Accumulated
}

extension DoubleEndedIteratorWitness {
    /// An impl whose own `try_rfold` tracks no caller is handed no location.
    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try tryRfold(iterator, initial, folder)
    }

    /// An impl whose own `next_back` tracks no caller is handed no location.
    public static func nextBack(_ iterator: MutRef<Value>, at location: Location) throws(Panic) -> Bound0.Item? {
        try nextBack(iterator)
    }

    /// An impl whose own `nth_back` tracks no caller is handed no location.
    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt, at location: Location) throws(Panic) -> Bound0.Item? {
        try nthBack(iterator, index)
    }

    /// An impl whose own `rfold` tracks no caller is handed no location.
    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>,
        at location: Location
    ) throws(Panic) -> Accumulated {
        try rfold(iterator, initial, folder)
    }
}

/// Rust's defaults of an impl of the program's, whose impl of `Iterator` drops its items.
extension DoubleEndedIteratorWitness where Bound0: IteratorImplWitness {
    /// `advance_back_by`, then `next_back`: the impl's own `advance_back_by` where it writes one,
    /// and otherwise Rust's, which steps back past them by `try_rfold`, each item dropped as it is
    /// passed over.
    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item? {
        if owns(.advanceBackBy) {
            let advanced = try advanceBackBy(
                iterator, index, StdLocations.current.iterators.iteratorNthBackAdvanceBackBy)
            guard case .ok = advanced else { return nil }
            return try nextBack(iterator, at: StdLocations.current.iterators.iteratorNthBackNextBack)
        }
        if index > 0 {
            let flow = try tryRfold(iterator, index, {
                (left: Swift.UInt, item: Bound0.Item) throws(Panic) -> Flow<Swift.UInt, Void> in
                try Bound0._dropItem(item)
                return left == 1 ? .stop(()) : .proceed(left - 1)
            }, at: StdLocations.current.iterators.iteratorAdvanceBackByTryRfold)
            guard case .stop = flow else { return nil }
        }
        return try nextBack(iterator, at: StdLocations.current.iterators.iteratorNthBackNextBack)
    }

    /// `next_back` until it gives nothing, which owns `iterator`: dropped once it is done, and as
    /// `next_back` or `folder` panics.
    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        var held = iterator
        let place = MutRef(get: { held }, set: { (written: Value) in held = written })
        var accumulated = initial
        do {
            while let item = try nextBack(place, at: StdLocations.current.iterators.iteratorRfoldNextBack) { accumulated = try folder.call(accumulated, item) }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try Bound0._dropValue(held) }
            throw panic
        }
        try Bound0._dropValue(held)
        return accumulated
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        while let item = try nextBack(iterator, at: StdLocations.current.iterators.iteratorTryRfoldNextBack) {
            switch try folder(accumulated, item) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        return .proceed(accumulated)
    }
}

/// What a standard iterator of the class `Source` is to a bound by `DoubleEndedIterator`.
public enum BackIteratingAs<Item, Source: Iter<Item>>: DoubleEndedIteratorWitness {
    public typealias Value = Source
    public typealias Bound0 = IteratingAs<Item, Source>

    public static func nextBack(_ iterator: MutRef<Source>) throws(Panic) -> Item? {
        try iterator.value.nextBack()
    }

    public static func nthBack(_ iterator: MutRef<Source>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try iterator.value.nthBack(index)
    }

    public static func rfold<Accumulated>(
        _ iterator: Source, _ initial: Accumulated,
        _ folder: Owning<Accumulated, Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try Panics.withCleanup({ () throws(Panic) -> Accumulated in
            try iterator.rfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Accumulated in
                try folder.call(accumulated, item)
            }
        }) { () throws(Panic) in
            try iterator.drop()
        }
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Source>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try iterator.value.tryRfold(initial, folder)
    }
}

/// What a `&mut` of a standard iterator of the class `Source` is to a bound by
/// `DoubleEndedIterator`, Rust's `impl DoubleEndedIterator for &mut I`: `rfold` folds the iterator
/// it borrows by its `try_rfold`, and leaves it to its owner.
public enum BackIteratingThrough<Item, Source: Iter<Item>>: DoubleEndedIteratorWitness {
    public typealias Value = Source
    public typealias Bound0 = IteratingThrough<Item, Source>

    public static func nextBack(_ iterator: MutRef<Source>) throws(Panic) -> Item? {
        try iterator.value.nextBack()
    }

    public static func nthBack(_ iterator: MutRef<Source>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try iterator.value.nthBack(index)
    }

    public static func rfold<Accumulated>(
        _ iterator: Source, _ initial: Accumulated,
        _ folder: Owning<Accumulated, Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        folded(try iterator.tryRfold(initial) {
            (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder.call(accumulated, item))
        })
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Source>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try iterator.value.tryRfold(initial, folder)
    }
}

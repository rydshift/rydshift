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
    /// reports.
    static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop>
}

extension DoubleEndedIteratorWitness {
    /// An impl whose own `try_rfold` tracks no caller is handed no location.
    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try tryRfold(iterator, initial, folder)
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
            return try nextBack(iterator)
        }
        if index > 0 {
            let flow = try tryRfold(iterator, index, {
                (left: Swift.UInt, item: Bound0.Item) throws(Panic) -> Flow<Swift.UInt, Void> in
                try Bound0._dropItem(item)
                return left == 1 ? .stop(()) : .proceed(left - 1)
            }, at: StdLocations.current.iterators.iteratorAdvanceBackByTryRfold)
            guard case .stop = flow else { return nil }
        }
        return try nextBack(iterator)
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
            while let item = try nextBack(place) { accumulated = try folder.call(accumulated, item) }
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
        while let item = try nextBack(iterator) {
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

/// A double-ended iterator a bound hands in that an adapter of the standard library owns: stepped
/// from either end by its impls, and dropped by `dropIterator` as the adapter drops, unless
/// `count` or `last` of its impl took it, which drop it themselves.
public final class SteppedBack<Witness: DoubleEndedIteratorWitness>: Iter<Witness.Bound0.Item> {
    var iterator: Witness.Value
    let dropIterator: (Witness.Value) throws(Panic) -> Void
    /// Whether `count` or `last` took the iterator.
    var taken = false

    public init(_ iterator: Witness.Value, _ dropIterator: @escaping (Witness.Value) throws(Panic) -> Void) {
        self.iterator = iterator
        self.dropIterator = dropIterator
    }

    override var programIterator: Any? { iterator }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { (written: Witness.Value) in self.iterator = written })
    }

    override func dropImpl() throws(Panic) {
        guard !taken else { return }
        try dropIterator(iterator)
    }

    // The impl's own provided consumers, which its witness gives Rust's defaults of.
    override func ownTryForEachImpl<Stop>(_ visitor: (Witness.Bound0.Item) throws(Panic) -> Flow<Void, Stop>)
        throws(Panic) -> Flow<Void, Stop>?
    {
        try Witness.Bound0.tryForEach(place, visitor)
    }
    override func ownTryFindImpl<Stop>(_ predicate: (Witness.Bound0.Item) throws(Panic) -> Flow<Swift.Bool, Stop>)
        throws(Panic) -> Flow<Witness.Bound0.Item?, Stop>?
    {
        try Witness.Bound0.tryFind(place, predicate)
    }
    override func ownTryReduceImpl<Stop>(_ reducer: (Witness.Bound0.Item, Witness.Bound0.Item) throws(Panic) -> Flow<Witness.Bound0.Item, Stop>)
        throws(Panic) -> Flow<Witness.Bound0.Item?, Stop>?
    {
        try Witness.Bound0.tryReduce(place, reducer)
    }
    override func ownAnyImpl(_ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try Witness.Bound0.any(place, predicate)
    }
    override func ownAnyImpl(_ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try Witness.Bound0.any(place, predicate, at: location)
    }
    override func ownAllImpl(_ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try Witness.Bound0.all(place, predicate)
    }
    override func ownAllImpl(_ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try Witness.Bound0.all(place, predicate, at: location)
    }
    override func ownFindImpl(_ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Witness.Bound0.Item?? {
        .some(try Witness.Bound0.find(place, predicate))
    }
    override func ownFindImpl(_ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Witness.Bound0.Item?? {
        .some(try Witness.Bound0.find(place, predicate, at: location))
    }
    override func ownPositionImpl(_ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt?? {
        .some(try Witness.Bound0.position(place, predicate))
    }
    override func ownFindMapImpl<Mapped>(_ mapper: (Witness.Bound0.Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped?? {
        .some(try Witness.Bound0.findMap(place, mapper))
    }
    override func ownReduceImpl(_ reducer: (Witness.Bound0.Item, Witness.Bound0.Item) throws(Panic) -> Witness.Bound0.Item) throws(Panic) -> Witness.Bound0.Item?? {
        taken = true
        return .some(try Witness.Bound0.reduce(iterator, reducer))
    }
    override func ownReduceImpl(_ reducer: (Witness.Bound0.Item, Witness.Bound0.Item) throws(Panic) -> Witness.Bound0.Item, at location: Location) throws(Panic) -> Witness.Bound0.Item?? {
        taken = true
        return .some(try Witness.Bound0.reduce(iterator, reducer, at: location))
    }
    override func ownMaxByImpl(_ compare: (Witness.Bound0.Item, Witness.Bound0.Item) throws(Panic) -> Ordering) throws(Panic) -> Witness.Bound0.Item?? {
        taken = true
        return .some(try Witness.Bound0.maxBy(iterator, compare))
    }
    override func ownMinByImpl(_ compare: (Witness.Bound0.Item, Witness.Bound0.Item) throws(Panic) -> Ordering) throws(Panic) -> Witness.Bound0.Item?? {
        taken = true
        return .some(try Witness.Bound0.minBy(iterator, compare))
    }

    override func nextImpl() throws(Panic) -> Witness.Bound0.Item? { try Witness.Bound0.next(place) }
    override func nextBackImpl() throws(Panic) -> Witness.Bound0.Item? { try Witness.nextBack(place) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try Witness.Bound0.sizeHint(iterator) }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try Witness.Bound0.sizeHint(iterator, at: location) }

    override func countImpl() throws(Panic) -> Swift.UInt {
        taken = true
        return try Witness.Bound0.count(iterator)
    }

    override func lastImpl() throws(Panic) -> Witness.Bound0.Item? {
        taken = true
        return try Witness.Bound0.last(iterator)
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.Bound0.nth(place, index)
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nthBack(place, index)
    }
    override func ownRfindImpl(
        _ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Witness.Bound0.Item?? {
        guard Witness.owns(.rfind) else { return nil }
        return .some(try withoutActuallyEscaping(predicate) {
            (escaped: @escaping (Witness.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Witness.Bound0.Item? in
            try Witness.rfind(place, Owning({ (item: Witness.Bound0.Item, _: Location, _: Location) throws(Panic) in
                try escaped(item)
            }, drop: nil), location)
        })
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.Bound0.fold(iterator, initial, Owning(escaped, drop: nil))
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.Bound0.tryFold(place, initial, folder)
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.rfold(iterator, initial, Owning(escaped, drop: nil))
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryRfold(place, initial, folder)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.Bound0.fold(iterator, initial, Owning(escaped, drop: nil), at: location)
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.Bound0.tryFold(place, initial, folder, at: location)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryRfold(place, initial, folder, at: location)
    }

    override func forEachImpl(_ visitor: (Witness.Bound0.Item) throws(Panic) -> Void) throws(Panic) {
        taken = true
        try withoutActuallyEscaping(visitor) {
            (escaped: @escaping (Witness.Bound0.Item) throws(Panic) -> Void) throws(Panic) -> Void in
            try Witness.Bound0.forEach(iterator, Owning(escaped, drop: nil))
        }
    }
}

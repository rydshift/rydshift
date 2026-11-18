// `Iterator` as a witness: what a bound by it hands generic code, the witness of an impl of the
// program's, whose defaults drop what Rust's do, and the iterators of the standard library's
// adapters that such a witness steps.

/// `Iterator` of `Value`, as a bound hands it: `next` and `nth` take the iterator through a
/// `&mut`, as Rust's do, and `count` and `last` take it by value, which they drop once they are
/// done, and as they panic, as a value of its type drops.
public protocol IteratorWitness: IteratorProvidedWitness {
    associatedtype Value
    associatedtype Item
    static func next(_ iterator: MutRef<Value>) throws(Panic) -> Item?
    static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint
    static func nth(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Item?
    static func count(_ iterator: Value) throws(Panic) -> Swift.UInt
    static func last(_ iterator: Value) throws(Panic) -> Item?
    /// `count` of a call through a bound, handed its location, which `Repeat`'s reports.
    static func count(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt
    /// `last` of a call through a bound, handed its location, which `Repeat`'s reports.
    static func last(_ iterator: Value, at location: Location) throws(Panic) -> Item?
    static func fold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>
    ) throws(Panic) -> Accumulated
    static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop>
    /// `fold` where the standard library calls it, which an impl's own that tracks its caller
    /// reports.
    static func fold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>,
        at location: Location
    ) throws(Panic) -> Accumulated
    /// `try_fold` where the standard library calls it, the same.
    static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop>
    static func forEach(_ iterator: Value, _ visitor: Owning<Item, Void>) throws(Panic)
    static func tryForEach<Stop>(
        _ iterator: MutRef<Value>, _ visitor: (Item) throws(Panic) -> Flow<Void, Stop>
    ) throws(Panic) -> Flow<Void, Stop>
    static func tryFind<Stop>(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>
    ) throws(Panic) -> Flow<Item?, Stop>
    static func tryReduce<Stop>(
        _ iterator: MutRef<Value>, _ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>
    ) throws(Panic) -> Flow<Item?, Stop>
    // The provided consumers of one closure an impl may write its own of (`OwnConsumers.swift`).
    static func any(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    static func all(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    static func find(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Item?
    static func position(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Swift.UInt?
    static func findMap<Mapped>(_ iterator: MutRef<Value>, _ mapper: (Item) throws(Panic) -> Mapped?)
        throws(Panic) -> Mapped?
    static func reduce(_ iterator: Value, _ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item?
    // `size_hint`, `any`, `all`, `find` and `reduce` where the standard library calls them, which
    // an impl's own that tracks its caller reports.
    static func sizeHint(_ iterator: Value, at location: Location) throws(Panic) -> SizeHint
    static func any(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Swift.Bool
    static func find(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Item?
    static func all(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Swift.Bool
    static func reduce(
        _ iterator: Value, _ reducer: (Item, Item) throws(Panic) -> Item, at location: Location
    ) throws(Panic) -> Item?
    static func maxBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    static func minBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    /// Drops an iterator taken by value, which generic code over the bound drops through it.
    static func _dropValue(_ iterator: Value) throws(Panic)
}

/// The glue of an iterator generic code takes by value, which drops through its bound's witness.
public enum IteratedGlue<Witness: IteratorWitness>: DropGlue {
    public static func drop(_ value: Witness.Value) throws(Panic) {
        try Witness._dropValue(value)
    }
}

extension IteratorWitness {
    /// Rust's default `try_for_each`: `try_fold` of nothing, through the impl's own `try_fold`.
    public static func tryForEach<Stop>(
        _ iterator: MutRef<Value>, _ visitor: (Item) throws(Panic) -> Flow<Void, Stop>
    ) throws(Panic) -> Flow<Void, Stop> {
        try tryFold(
            iterator, (), { (_: Void, item: Item) throws(Panic) -> Flow<Void, Stop> in try visitor(item) },
            at: StdLocations.current.iterators.iteratorTryForEachTryFold)
    }

    /// An impl whose own `fold` tracks no caller is handed no location.
    public static func fold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>,
        at location: Location
    ) throws(Panic) -> Accumulated {
        try fold(iterator, initial, folder)
    }

    /// An impl whose own `try_fold` tracks no caller is handed no location.
    public static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try tryFold(iterator, initial, folder)
    }

    /// An impl whose own `size_hint` tracks no caller is handed no location.
    public static func sizeHint(_ iterator: Value, at location: Location) throws(Panic) -> SizeHint {
        try sizeHint(iterator)
    }

    /// An impl whose own `any` tracks no caller is handed no location.
    public static func any(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try any(iterator, predicate)
    }

    /// An impl whose own `find` tracks no caller is handed no location.
    public static func find(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Item? {
        try find(iterator, predicate)
    }

    /// An impl whose own `all` tracks no caller is handed no location.
    public static func all(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try all(iterator, predicate)
    }

    /// An impl whose own `reduce` tracks no caller is handed no location.
    public static func reduce(
        _ iterator: Value, _ reducer: (Item, Item) throws(Panic) -> Item, at location: Location
    ) throws(Panic) -> Item? {
        try reduce(iterator, reducer)
    }

    public static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint {
        (0, nil)
    }

    /// An impl of the program's tracks no caller of `count`.
    public static func count(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        try count(iterator)
    }

    /// An impl of the program's tracks no caller of `last`.
    public static func last(_ iterator: Value, at location: Location) throws(Panic) -> Item? {
        try last(iterator)
    }
}

/// The witness of an impl of `Iterator` of the program's. A method the impl writes is its own,
/// and any other Rust's default, which drops each item it passes over by `_dropItem` and the
/// iterator it takes by value by `_dropValue`.
public protocol IteratorImplWitness: IteratorWitness {
    static func _dropItem(_ item: Item) throws(Panic)
}

extension IteratorImplWitness {
    /// `advance_by`, then `next`: the impl's own `advance_by` where it writes one, and otherwise
    /// Rust's, which steps past them by `try_fold`, each item dropped as it is passed over.
    public static func nth(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Item? {
        if owns(.advanceBy) {
            let advanced = try advanceBy(iterator, index, StdLocations.current.iterators.iteratorNthAdvanceBy)
            guard case .ok = advanced else { return nil }
            return try next(iterator)
        }
        // Rust's `advance_by` steps past them by `try_fold`.
        if index > 0 {
            let flow = try tryFold(iterator, index, {
                (left: Swift.UInt, item: Item) throws(Panic) -> Flow<Swift.UInt, Void> in
                try _dropItem(item)
                return left == 1 ? .stop(()) : .proceed(left - 1)
            }, at: StdLocations.current.iterators.iteratorAdvanceByTryFold)
            guard case .stop = flow else { return nil }
        }
        return try next(iterator)
    }

    /// `fold(0, |count, _| count + 1)`: each item dropped once it is counted.
    public static func count(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try fold(iterator, 0, Owning({ (counted: Swift.UInt, item: Item) throws(Panic) in
            try Panics.withCleanup({ () throws(Panic) in try Integer<Swift.UInt>.add(
                counted, 1, at: StdLocations.current.iterators.iteratorCountAdd) }) {
                () throws(Panic) in try _dropItem(item)
            }
        }, drop: nil), at: StdLocations.current.iterators.iteratorCountFold)
    }

    /// `fold(None, |_, x| Some(x))`: each item it holds dropped once it takes the next. Where that
    /// drop panics, the next is not dropped, as Rust drops nothing a function gives once a drop
    /// after it panics.
    public static func last(_ iterator: Value) throws(Panic) -> Item? {
        try fold(iterator, nil, Owning({ (previous: Item?, item: Item) throws(Panic) in
            if let previous { try _dropItem(previous) }
            return item
        }, drop: nil), at: StdLocations.current.iterators.iteratorLastFold)
    }

    public static func fold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try consumingFold(iterator, initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try folder.call(accumulated, item)
        }
    }

    public static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        while let item = try next(iterator) {
            switch try folder(accumulated, item) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        return .proceed(accumulated)
    }

    public static func forEach(_ iterator: Value, _ visitor: Owning<Item, Void>) throws(Panic) {
        _ = try fold(iterator, (), Owning({ (_: Void, item: Item) throws(Panic) in
            try visitor.call(item)
        }, drop: nil), at: StdLocations.current.iterators.iteratorForEachFold)
    }

    /// Rust's default `fold`, which owns `iterator`: dropped once `next` gives nothing, and as
    /// `next` or `folder` panics.
    static func consumingFold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var held = iterator
        let place = MutRef(get: { held }, set: { (written: Value) in held = written })
        var accumulated = initial
        do {
            while let item = try next(place) { accumulated = try folder(accumulated, item) }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try _dropValue(held) }
            throw panic
        }
        try _dropValue(held)
        return accumulated
    }
}

/// An iterator of the program's, stepped by its impl, as the standard library's adapters hold
/// one that has nothing to drop. `count` and `last` are its impl's, which take it.
public final class Stepped<Witness: IteratorWitness>: Iter<Witness.Item> {
    var iterator: Witness.Value

    public init(_ iterator: Witness.Value) {
        self.iterator = iterator
    }

    override var programIterator: Any? { iterator }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { written in self.iterator = written })
    }

    override func nextImpl() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try Witness.sizeHint(iterator) }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try Witness.sizeHint(iterator, at: location) }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Item? { try Witness.nth(place, index) }
    override func countImpl() throws(Panic) -> Swift.UInt { try Witness.count(iterator) }
    // The impl's own provided consumers, which its witness gives Rust's defaults of.
    override func ownTryForEachImpl<Stop>(_ visitor: (Witness.Item) throws(Panic) -> Flow<Void, Stop>)
        throws(Panic) -> Flow<Void, Stop>?
    {
        try Witness.tryForEach(place, visitor)
    }
    override func ownTryFindImpl<Stop>(_ predicate: (Witness.Item) throws(Panic) -> Flow<Swift.Bool, Stop>)
        throws(Panic) -> Flow<Witness.Item?, Stop>?
    {
        try Witness.tryFind(place, predicate)
    }
    override func ownTryReduceImpl<Stop>(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Flow<Witness.Item, Stop>)
        throws(Panic) -> Flow<Witness.Item?, Stop>?
    {
        try Witness.tryReduce(place, reducer)
    }
    override func ownAnyImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try Witness.any(place, predicate)
    }
    override func ownAnyImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try Witness.any(place, predicate, at: location)
    }
    override func ownAllImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try Witness.all(place, predicate)
    }
    override func ownAllImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try Witness.all(place, predicate, at: location)
    }
    override func ownFindImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Witness.Item?? {
        .some(try Witness.find(place, predicate))
    }
    override func ownFindImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Witness.Item?? {
        .some(try Witness.find(place, predicate, at: location))
    }
    override func ownPositionImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt?? {
        .some(try Witness.position(place, predicate))
    }
    override func ownFindMapImpl<Mapped>(_ mapper: (Witness.Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped?? {
        .some(try Witness.findMap(place, mapper))
    }
    override func ownReduceImpl(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Witness.Item) throws(Panic) -> Witness.Item?? {
        .some(try Witness.reduce(iterator, reducer))
    }
    override func ownReduceImpl(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Witness.Item, at location: Location) throws(Panic) -> Witness.Item?? {
        .some(try Witness.reduce(iterator, reducer, at: location))
    }
    override func ownMaxByImpl(_ compare: (Witness.Item, Witness.Item) throws(Panic) -> Ordering) throws(Panic) -> Witness.Item?? {
        .some(try Witness.maxBy(iterator, compare))
    }
    override func ownMinByImpl(_ compare: (Witness.Item, Witness.Item) throws(Panic) -> Ordering) throws(Panic) -> Witness.Item?? {
        .some(try Witness.minBy(iterator, compare))
    }
    override func lastImpl() throws(Panic) -> Witness.Item? { try Witness.last(iterator) }
    override func countImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try Witness.count(iterator, at: location)
    }
    override func lastImpl(at location: Location) throws(Panic) -> Witness.Item? {
        try Witness.last(iterator, at: location)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.fold(iterator, initial, Owning(escaped, drop: nil))
        }
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryFold(place, initial, folder)
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryFold(place, initial, folder, at: location)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.fold(iterator, initial, Owning(escaped, drop: nil), at: location)
        }
    }
    override func forEachImpl(_ visitor: (Witness.Item) throws(Panic) -> Void) throws(Panic) {
        try withoutActuallyEscaping(visitor) {
            (escaped: @escaping (Witness.Item) throws(Panic) -> Void) throws(Panic) -> Void in
            try Witness.forEach(iterator, Owning(escaped, drop: nil))
        }
    }
}

/// What a standard iterator is to a bound by `Iterator`: the iterator, stepped by its own methods.
public typealias Iterating<Item> = IteratingAs<Item, Iter<Item>>

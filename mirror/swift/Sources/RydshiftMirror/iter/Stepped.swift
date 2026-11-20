// An iterator of the program's, or one a bound hands in, as the runtime's adapters hold it: stepped
// by its impls through their witnesses, each method the impl's own where it writes one and Rust's
// default where it does not, and each that the standard library calls from a place of its own
// handed that place. One kind for each set of the iterator traits its bound proves.

/// An iterator stepped by its impl of `Iterator`. One an adapter owns is dropped by
/// `dropIterator` as the adapter drops, unless a method of its impl that takes it by value took
/// it, which drops it itself.
public class SteppedOwning<Witness: IteratorWitness>: Iter<Witness.Item> {
    var iterator: Witness.Value
    let dropIterator: ((Witness.Value) throws(Panic) -> Void)?
    /// Whether a method that takes it by value took the iterator.
    var taken = false

    public init(_ iterator: Witness.Value, _ dropIterator: @escaping (Witness.Value) throws(Panic) -> Void) {
        self.iterator = iterator
        self.dropIterator = dropIterator
    }

    /// One the adapter holds that has nothing to drop.
    init(holding iterator: Witness.Value) {
        self.iterator = iterator
        dropIterator = nil
    }

    override var programIterator: Any? { iterator }

    /// Another of its kind holding `iterator`, a clone of the one it holds, dropped as it drops it.
    func holdingClone(_ iterator: Witness.Value) -> AnyObject {
        guard let dropIterator else { return SteppedOwning(holding: iterator) }
        return SteppedOwning(iterator, dropIterator)
    }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { (written: Witness.Value) in self.iterator = written })
    }

    override func dropImpl() throws(Panic) {
        guard !taken else { return }
        try dropIterator?(iterator)
    }

    /// What `consume` gives of the iterator it takes by value.
    func taking<Result>(_ consume: () throws(Panic) -> Result) throws(Panic) -> Result {
        taken = true
        return try consume()
    }

    override func nextImpl() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override func nextImpl(at location: Location) throws(Panic) -> Witness.Item? { try Witness.next(place, at: location) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try Witness.sizeHint(iterator) }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try Witness.sizeHint(iterator, at: location) }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Item? { try Witness.nth(place, index) }
    override func nthImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Witness.Item? {
        try Witness.nth(place, index, at: location)
    }

    /// The impl's own `advance_by` where it writes one, and otherwise Rust's.
    override func advanceByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        guard Witness.owns(.advanceBy) else { return try advanceByImpl(count) }
        switch try Witness.advanceBy(place, count, location) {
        case .ok: return 0
        case .err(let left): return left
        }
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        try taking { () throws(Panic) in try Witness.count(iterator) }
    }
    override func countImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try taking { () throws(Panic) in try Witness.count(iterator, at: location) }
    }
    override func lastImpl() throws(Panic) -> Witness.Item? {
        try taking { () throws(Panic) in try Witness.last(iterator) }
    }
    override func lastImpl(at location: Location) throws(Panic) -> Witness.Item? {
        try taking { () throws(Panic) in try Witness.last(iterator, at: location) }
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try taking { () throws(Panic) in
            try withoutActuallyEscaping(folder) {
                (escaped: @escaping (Accumulated, Witness.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
                try Witness.fold(iterator, initial, Owning(escaped, drop: nil))
            }
        }
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try taking { () throws(Panic) in
            try withoutActuallyEscaping(folder) {
                (escaped: @escaping (Accumulated, Witness.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
                try Witness.fold(iterator, initial, Owning(escaped, drop: nil), at: location)
            }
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
    override func forEachImpl(_ visitor: (Witness.Item) throws(Panic) -> Void) throws(Panic) {
        try taking { () throws(Panic) in
            try withoutActuallyEscaping(visitor) {
                (escaped: @escaping (Witness.Item) throws(Panic) -> Void) throws(Panic) -> Void in
                try Witness.forEach(iterator, Owning(escaped, drop: nil))
            }
        }
    }
    override func forEachImpl(
        _ visitor: (Witness.Item) throws(Panic) -> Void, at location: Location
    ) throws(Panic) {
        try taking { () throws(Panic) in
            try withoutActuallyEscaping(visitor) {
                (escaped: @escaping (Witness.Item) throws(Panic) -> Void) throws(Panic) -> Void in
                try Witness.forEach(iterator, Owning(escaped, drop: nil), at: location)
            }
        }
    }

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
    override func ownFindMapImpl<Mapped>(_ mapper: (Witness.Item) throws(Panic) -> Mapped?, at location: Location) throws(Panic) -> Mapped?? {
        .some(try Witness.findMap(place, mapper, at: location))
    }
    override func ownReduceImpl(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Witness.Item) throws(Panic) -> Witness.Item?? {
        try taking { () throws(Panic) in .some(try Witness.reduce(iterator, reducer)) }
    }
    override func ownReduceImpl(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Witness.Item, at location: Location) throws(Panic) -> Witness.Item?? {
        try taking { () throws(Panic) in .some(try Witness.reduce(iterator, reducer, at: location)) }
    }
    override func ownMaxByImpl(_ compare: (Witness.Item, Witness.Item) throws(Panic) -> Ordering) throws(Panic) -> Witness.Item?? {
        try taking { () throws(Panic) in .some(try Witness.maxBy(iterator, compare)) }
    }
    override func ownMinByImpl(_ compare: (Witness.Item, Witness.Item) throws(Panic) -> Ordering) throws(Panic) -> Witness.Item?? {
        try taking { () throws(Panic) in .some(try Witness.minBy(iterator, compare)) }
    }
}

/// An iterator of the program's that the standard library's adapters hold and that has nothing
/// to drop.
public final class Stepped<Witness: IteratorWitness>: SteppedOwning<Witness> {
    public init(_ iterator: Witness.Value) {
        super.init(holding: iterator)
    }

    override func holdingClone(_ iterator: Witness.Value) -> AnyObject {
        Stepped(iterator)
    }
}

/// A double-ended iterator, stepped from the back by its impl of `DoubleEndedIterator`.
public class SteppedBack<Witness: DoubleEndedIteratorWitness>: SteppedOwning<Witness.Bound0> {
    override func holdingClone(_ iterator: Witness.Value) -> AnyObject {
        guard let dropIterator else { return SteppedOwning<Witness.Bound0>(holding: iterator) }
        return SteppedBack(iterator, dropIterator)
    }

    override func nextBackImpl() throws(Panic) -> Witness.Bound0.Item? { try Witness.nextBack(place) }
    override func nextBackImpl(at location: Location) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nextBack(place, at: location)
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? { try Witness.nthBack(place, index) }
    override func nthBackImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nthBack(place, index, at: location)
    }

    /// The impl's own `advance_back_by` where it writes one, and otherwise Rust's.
    override func advanceBackByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        guard Witness.owns(.advanceBackBy) else { return try advanceBackByImpl(count) }
        switch try Witness.advanceBackBy(place, count, location) {
        case .ok: return 0
        case .err(let left): return left
        }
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

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try taking { () throws(Panic) in
            try withoutActuallyEscaping(folder) {
                (escaped: @escaping (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
                try Witness.rfold(iterator, initial, Owning(escaped, drop: nil))
            }
        }
    }
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try taking { () throws(Panic) in
            try withoutActuallyEscaping(folder) {
                (escaped: @escaping (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
                try Witness.rfold(iterator, initial, Owning(escaped, drop: nil), at: location)
            }
        }
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryRfold(place, initial, folder)
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryRfold(place, initial, folder, at: location)
    }
}

/// An iterator a bound says the length of, asked it by its impl of `ExactSizeIterator`.
public final class SteppedExact<Witness: ExactSizeIteratorWitness>: SteppedOwning<Witness.Bound0> {
    /// One the adapter holds that has nothing to drop.
    public convenience init(_ iterator: Witness.Value) {
        self.init(holding: iterator)
    }

    override func holdingClone(_ iterator: Witness.Value) -> AnyObject {
        guard let dropIterator else { return SteppedExact(iterator) }
        return SteppedExact(iterator, dropIterator)
    }

    override func lenImpl() throws(Panic) -> Swift.UInt { try Witness.len(iterator) }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt { try Witness.len(iterator, at: location) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool {
        try isEmptyImpl(at: StdLocations.current.iterators.iteratorIsEmptyLen)
    }
    /// The impl's own `is_empty` where it writes one, and otherwise Rust's.
    override func isEmptyImpl(at location: Location) throws(Panic) -> Swift.Bool {
        guard Witness.owns(.isEmpty) else { return try super.isEmptyImpl() }
        return try Witness.isEmpty(iterator, location)
    }
}

/// A double-ended iterator a bound also says the length of.
public final class SteppedBackExact<
    Back: DoubleEndedIteratorWitness, Exact: ExactSizeIteratorWitness
>: SteppedBack<Back> where Back.Value == Exact.Value, Back.Bound0 == Exact.Bound0 {
    override func holdingClone(_ iterator: Back.Value) -> AnyObject {
        guard let dropIterator else { return SteppedOwning<Back.Bound0>(holding: iterator) }
        return SteppedBackExact(iterator, dropIterator)
    }

    override func lenImpl() throws(Panic) -> Swift.UInt { try Exact.len(iterator) }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt { try Exact.len(iterator, at: location) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool {
        try isEmptyImpl(at: StdLocations.current.iterators.iteratorIsEmptyLen)
    }
    /// The impl's own `is_empty` where it writes one, and otherwise Rust's.
    override func isEmptyImpl(at location: Location) throws(Panic) -> Swift.Bool {
        guard Exact.owns(.isEmpty) else { return try super.isEmptyImpl() }
        return try Exact.isEmpty(iterator, location)
    }
}

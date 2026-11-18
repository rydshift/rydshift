// Iterators behind `&mut` that preserve the capabilities Rust forwards for `&mut I`.

/// An iterator behind `&mut`, stepped through its `Iterator` witness. Where the call's `Self` is
/// the iterator it borrows, which a method of `&mut self` is handed, `reachesOwn` says so, and
/// the impl's own of those methods run; where it is the `&mut`, they are Rust's defaults over
/// what the borrow forwards.
public class BorrowedCapable<Witness: IteratorWitness>: Iter<Witness.Item> {
    let place: MutRef<Witness.Value>
    let reachesOwn: Swift.Bool

    public init(_ place: MutRef<Witness.Value>, reachesOwn: Swift.Bool = false) {
        self.place = place
        self.reachesOwn = reachesOwn
    }

    override var programIterator: Any? { place }

    override func nextImpl() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try Witness.sizeHint(place.value) }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try Witness.sizeHint(place.value, at: location) }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Item? {
        try Witness.nth(place, index)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try Witness.tryFold(place, initial) {
            (accumulated: Accumulated, item: Witness.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryFold(place, initial, folder)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try Witness.tryFold(place, initial, {
            (accumulated: Accumulated, item: Witness.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        }, at: location))
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryFold(place, initial, folder, at: location)
    }
    override func ownTryForEachImpl<Stop>(_ visitor: (Witness.Item) throws(Panic) -> Flow<Void, Stop>)
        throws(Panic) -> Flow<Void, Stop>?
    {
        reachesOwn ? try Witness.tryForEach(place, visitor) : nil
    }
    override func ownTryFindImpl<Stop>(_ predicate: (Witness.Item) throws(Panic) -> Flow<Swift.Bool, Stop>)
        throws(Panic) -> Flow<Witness.Item?, Stop>?
    {
        reachesOwn ? try Witness.tryFind(place, predicate) : nil
    }
    override func ownTryReduceImpl<Stop>(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Flow<Witness.Item, Stop>)
        throws(Panic) -> Flow<Witness.Item?, Stop>?
    {
        reachesOwn ? try Witness.tryReduce(place, reducer) : nil
    }
    override func ownAnyImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        reachesOwn ? try Witness.any(place, predicate) : nil
    }
    override func ownAnyImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        reachesOwn ? try Witness.any(place, predicate, at: location) : nil
    }
    override func ownAllImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        reachesOwn ? try Witness.all(place, predicate) : nil
    }
    override func ownAllImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        reachesOwn ? try Witness.all(place, predicate, at: location) : nil
    }
    override func ownFindImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Witness.Item?? {
        reachesOwn ? .some(try Witness.find(place, predicate)) : nil
    }
    override func ownFindImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Witness.Item?? {
        reachesOwn ? .some(try Witness.find(place, predicate, at: location)) : nil
    }
    override func ownPositionImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt?? {
        reachesOwn ? .some(try Witness.position(place, predicate)) : nil
    }
    override func ownFindMapImpl<Mapped>(_ mapper: (Witness.Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped?? {
        reachesOwn ? .some(try Witness.findMap(place, mapper)) : nil
    }
}

/// An iterator of the program's behind a `&mut`, stepped in the place it borrows, as Rust's
/// `impl Iterator for &mut I` forwards `next` and `nth` to it.
public final class Borrowed<Witness: IteratorWitness>: BorrowedCapable<Witness> {}

/// A double-ended iterator behind `&mut`.
public final class BorrowedBack<Witness: DoubleEndedIteratorWitness>:
    BorrowedCapable<Witness.Bound0>
{
    override func nextBackImpl() throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nextBack(place)
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nthBack(place, index)
    }
    override func ownRfindImpl(
        _ predicate: (Witness.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Witness.Bound0.Item?? {
        guard reachesOwn, Witness.owns(.rfind) else { return nil }
        return .some(try withoutActuallyEscaping(predicate) {
            (escaped: @escaping (Witness.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Witness.Bound0.Item? in
            try Witness.rfind(place, Owning({ (item: Witness.Bound0.Item, _: Location, _: Location) throws(Panic) in
                try escaped(item)
            }, drop: nil), location)
        })
    }
    /// Rust's `rfold` of `&mut I`, its `try_rfold`, which is what the borrow reaches.
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try Witness.tryRfold(place, initial) {
            (accumulated: Accumulated, item: Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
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

/// An exact-size iterator behind `&mut`.
public final class BorrowedExact<Witness: ExactSizeIteratorWitness>:
    BorrowedCapable<Witness.Bound0>
{
    override func lenImpl() throws(Panic) -> Swift.UInt { try Witness.len(place.value) }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt { try Witness.len(place.value, at: location) }
}

/// A double-ended, exact-size iterator behind `&mut`.
public final class BorrowedBackExact<Back: DoubleEndedIteratorWitness, Exact: ExactSizeIteratorWitness>:
    BorrowedCapable<Back.Bound0>
where Back.Value == Exact.Value, Back.Bound0 == Exact.Bound0 {
    override func nextBackImpl() throws(Panic) -> Back.Bound0.Item? {
        try Back.nextBack(place)
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Back.Bound0.Item? {
        try Back.nthBack(place, index)
    }
    override func ownRfindImpl(
        _ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Back.Bound0.Item?? {
        guard reachesOwn, Back.owns(.rfind) else { return nil }
        return .some(try withoutActuallyEscaping(predicate) {
            (escaped: @escaping (Back.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Back.Bound0.Item? in
            try Back.rfind(place, Owning({ (item: Back.Bound0.Item, _: Location, _: Location) throws(Panic) in
                try escaped(item)
            }, drop: nil), location)
        })
    }
    /// Rust's `rfold` of `&mut I`, its `try_rfold`, which is what the borrow reaches.
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try Back.tryRfold(place, initial) {
            (accumulated: Accumulated, item: Back.Bound0.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Back.tryRfold(place, initial, folder)
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Back.tryRfold(place, initial, folder, at: location)
    }
    override func lenImpl() throws(Panic) -> Swift.UInt { try Exact.len(place.value) }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt { try Exact.len(place.value, at: location) }
}

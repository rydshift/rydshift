// Iterators behind `&mut` that preserve the capabilities Rust forwards for `&mut I`.

/// An iterator behind `&mut`, stepped through its `Iterator` witness. Where the call's `Self` is
/// the iterator it borrows, which a method of `&mut self` is handed, `reachesOwn` says so, and
/// the impl's own of those methods run where they were called; where it is the `&mut`, each is
/// what Rust's `impl Iterator for &mut I` forwards, called where that impl calls it, and the rest
/// are Rust's defaults over those.
public class BorrowedCapable<Witness: IteratorWitness>: Iter<Witness.Item> {
    let place: MutRef<Witness.Value>
    let reachesOwn: Swift.Bool

    public init(_ place: MutRef<Witness.Value>, reachesOwn: Swift.Bool = false) {
        self.place = place
        self.reachesOwn = reachesOwn
    }

    override var programIterator: Any? { place }

    /// The iterator of an object that owns what it steps, which `drop` drops as the object drops.
    public func owning(_ drop: @escaping () throws(Panic) -> Void) -> Self {
        closureDrop = drop
        return self
    }

    override func dropImpl() throws(Panic) { try dropClosure() }

    /// Where a method it forwards is called: `location`, where `Self` is the iterator, and
    /// otherwise `forwarded`, where Rust's `&mut` impl calls it.
    func site(_ forwarded: Location, _ location: Location) -> Location {
        reachesOwn ? location : forwarded
    }

    override func nextImpl() throws(Panic) -> Witness.Item? {
        reachesOwn ? try Witness.next(place) : try Witness.next(place, at: StdLocations.current.iterators.mutRefNextNext)
    }
    override func nextImpl(at location: Location) throws(Panic) -> Witness.Item? {
        try Witness.next(place, at: site(StdLocations.current.iterators.mutRefNextNext, location))
    }
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        reachesOwn
            ? try Witness.sizeHint(place.value)
            : try Witness.sizeHint(place.value, at: StdLocations.current.iterators.mutRefSizeHintSizeHint)
    }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint {
        try Witness.sizeHint(place.value, at: site(StdLocations.current.iterators.mutRefSizeHintSizeHint, location))
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Item? {
        reachesOwn ? try Witness.nth(place, index) : try Witness.nth(place, index, at: StdLocations.current.iterators.mutRefNthNth)
    }
    override func nthImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Witness.Item? {
        try Witness.nth(place, index, at: site(StdLocations.current.iterators.mutRefNthNth, location))
    }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try advanceByImpl(count, at: StdLocations.current.iterators.mutRefAdvanceByAdvanceBy)
    }
    /// The impl's own `advance_by` where it writes one, and otherwise Rust's.
    override func advanceByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        guard Witness.owns(.advanceBy) else { return try super.advanceByImpl(count) }
        switch try Witness.advanceBy(place, count, site(StdLocations.current.iterators.mutRefAdvanceByAdvanceBy, location)) {
        case .ok: return 0
        case .err(let left): return left
        }
    }
    /// Rust's `fold` of `&mut I`, its `try_fold`, which is what the borrow reaches.
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryFoldImpl(initial) {
            (accumulated: Accumulated, item: Witness.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryFoldImpl(initial, at: location) {
            (accumulated: Accumulated, item: Witness.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        reachesOwn
            ? try Witness.tryFold(place, initial, folder)
            : try Witness.tryFold(place, initial, folder, at: StdLocations.current.iterators.mutRefTryFoldTryFold)
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryFold(place, initial, folder, at: site(StdLocations.current.iterators.mutRefTryFoldTryFold, location))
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
    override func ownFindMapImpl<Mapped>(_ mapper: (Witness.Item) throws(Panic) -> Mapped?, at location: Location) throws(Panic) -> Mapped?? {
        reachesOwn ? .some(try Witness.findMap(place, mapper, at: location)) : nil
    }
}

/// An iterator of the program's behind a `&mut`, stepped in the place it borrows, as Rust's
/// `impl Iterator for &mut I` forwards `next` and `nth` to it.
public final class Borrowed<Witness: IteratorWitness>: BorrowedCapable<Witness> {}

/// A double-ended iterator behind `&mut`.
public class BorrowedBack<Witness: DoubleEndedIteratorWitness>: BorrowedCapable<Witness.Bound0> {
    override func nextBackImpl() throws(Panic) -> Witness.Bound0.Item? {
        reachesOwn ? try Witness.nextBack(place) : try Witness.nextBack(place, at: StdLocations.current.iterators.mutRefNextBackNextBack)
    }
    override func nextBackImpl(at location: Location) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nextBack(place, at: site(StdLocations.current.iterators.mutRefNextBackNextBack, location))
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        reachesOwn
            ? try Witness.nthBack(place, index)
            : try Witness.nthBack(place, index, at: StdLocations.current.iterators.mutRefNthBackNthBack)
    }
    override func nthBackImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nthBack(place, index, at: site(StdLocations.current.iterators.mutRefNthBackNthBack, location))
    }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try advanceBackByImpl(count, at: StdLocations.current.iterators.mutRefAdvanceBackByAdvanceBackBy)
    }
    /// The impl's own `advance_back_by` where it writes one, and otherwise Rust's.
    override func advanceBackByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        guard Witness.owns(.advanceBackBy) else { return try super.advanceBackByImpl(count) }
        let at = site(StdLocations.current.iterators.mutRefAdvanceBackByAdvanceBackBy, location)
        switch try Witness.advanceBackBy(place, count, at) {
        case .ok: return 0
        case .err(let left): return left
        }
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
        folded(try tryRfoldImpl(initial) {
            (accumulated: Accumulated, item: Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryRfoldImpl(initial, at: location) {
            (accumulated: Accumulated, item: Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        reachesOwn
            ? try Witness.tryRfold(place, initial, folder)
            : try Witness.tryRfold(place, initial, folder, at: StdLocations.current.iterators.mutRefTryRfoldTryRfold)
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryRfold(place, initial, folder, at: site(StdLocations.current.iterators.mutRefTryRfoldTryRfold, location))
    }
}

/// An exact-size iterator behind `&mut`.
public final class BorrowedExact<Witness: ExactSizeIteratorWitness>: BorrowedCapable<Witness.Bound0> {
    override func lenImpl() throws(Panic) -> Swift.UInt { try lenImpl(at: StdLocations.current.iterators.mutRefLenLen) }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try Witness.len(place.value, at: site(StdLocations.current.iterators.mutRefLenLen, location))
    }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool {
        try isEmptyImpl(at: StdLocations.current.iterators.mutRefIsEmptyIsEmpty)
    }
    /// The impl's own `is_empty` where it writes one, and otherwise Rust's.
    override func isEmptyImpl(at location: Location) throws(Panic) -> Swift.Bool {
        guard Witness.owns(.isEmpty) else { return try super.isEmptyImpl() }
        return try Witness.isEmpty(place.value, site(StdLocations.current.iterators.mutRefIsEmptyIsEmpty, location))
    }
}

/// A double-ended, exact-size iterator behind `&mut`.
public final class BorrowedBackExact<Back: DoubleEndedIteratorWitness, Exact: ExactSizeIteratorWitness>:
    BorrowedBack<Back>
where Back.Value == Exact.Value, Back.Bound0 == Exact.Bound0 {
    override func lenImpl() throws(Panic) -> Swift.UInt { try lenImpl(at: StdLocations.current.iterators.mutRefLenLen) }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try Exact.len(place.value, at: site(StdLocations.current.iterators.mutRefLenLen, location))
    }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool {
        try isEmptyImpl(at: StdLocations.current.iterators.mutRefIsEmptyIsEmpty)
    }
    /// The impl's own `is_empty` where it writes one, and otherwise Rust's.
    override func isEmptyImpl(at location: Location) throws(Panic) -> Swift.Bool {
        guard Exact.owns(.isEmpty) else { return try super.isEmptyImpl() }
        return try Exact.isEmpty(place.value, site(StdLocations.current.iterators.mutRefIsEmptyIsEmpty, location))
    }
}

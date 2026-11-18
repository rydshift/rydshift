// An owned iterator that preserves both `DoubleEndedIterator` and `ExactSizeIterator`.

public final class SteppedBackExact<
    Back: DoubleEndedIteratorWitness, Exact: ExactSizeIteratorWitness
>: Iter<Back.Bound0.Item> where Back.Value == Exact.Value, Back.Bound0 == Exact.Bound0 {
    let base: SteppedBack<Back>

    public init(
        _ iterator: Back.Value,
        _ dropIterator: @escaping (Back.Value) throws(Panic) -> Void
    ) {
        base = SteppedBack(iterator, dropIterator)
    }

    override func dropImpl() throws(Panic) { try base.drop() }
    override func ownTryForEachImpl<Stop>(_ visitor: (Back.Bound0.Item) throws(Panic) -> Flow<Void, Stop>)
        throws(Panic) -> Flow<Void, Stop>?
    {
        try base.ownTryForEach(visitor)
    }
    override func ownTryFindImpl<Stop>(_ predicate: (Back.Bound0.Item) throws(Panic) -> Flow<Swift.Bool, Stop>)
        throws(Panic) -> Flow<Back.Bound0.Item?, Stop>?
    {
        try base.ownTryFind(predicate)
    }
    override func ownTryReduceImpl<Stop>(
        _ reducer: (Back.Bound0.Item, Back.Bound0.Item) throws(Panic) -> Flow<Back.Bound0.Item, Stop>
    ) throws(Panic) -> Flow<Back.Bound0.Item?, Stop>? {
        try base.ownTryReduce(reducer)
    }
    override func ownAnyImpl(_ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try base.ownAny(predicate)
    }
    override func ownAnyImpl(_ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try base.ownAny(predicate, at: location)
    }
    override func ownAllImpl(_ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try base.ownAll(predicate)
    }
    override func ownAllImpl(_ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try base.ownAll(predicate, at: location)
    }
    override func ownFindImpl(_ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Back.Bound0.Item??
    {
        try base.ownFind(predicate)
    }
    override func ownFindImpl(_ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic)
        -> Back.Bound0.Item??
    {
        try base.ownFind(predicate, at: location)
    }
    override func ownPositionImpl(_ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.UInt??
    {
        try base.ownPosition(predicate)
    }
    override func ownFindMapImpl<Mapped>(_ mapper: (Back.Bound0.Item) throws(Panic) -> Mapped?) throws(Panic)
        -> Mapped??
    {
        try base.ownFindMap(mapper)
    }
    override func ownReduceImpl(
        _ reducer: (Back.Bound0.Item, Back.Bound0.Item) throws(Panic) -> Back.Bound0.Item
    ) throws(Panic) -> Back.Bound0.Item?? {
        try base.ownReduce(reducer)
    }
    override func ownReduceImpl(
        _ reducer: (Back.Bound0.Item, Back.Bound0.Item) throws(Panic) -> Back.Bound0.Item, at location: Location
    ) throws(Panic) -> Back.Bound0.Item?? {
        try base.ownReduce(reducer, at: location)
    }
    override func ownMaxByImpl(_ compare: (Back.Bound0.Item, Back.Bound0.Item) throws(Panic) -> Ordering)
        throws(Panic) -> Back.Bound0.Item??
    {
        try base.ownMaxBy(compare)
    }
    override func ownMinByImpl(_ compare: (Back.Bound0.Item, Back.Bound0.Item) throws(Panic) -> Ordering)
        throws(Panic) -> Back.Bound0.Item??
    {
        try base.ownMinBy(compare)
    }
    override func nextImpl() throws(Panic) -> Back.Bound0.Item? { try base.next() }
    override func nextBackImpl() throws(Panic) -> Back.Bound0.Item? { try base.nextBack() }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try base.sizeHint() }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try base.sizeHint(at: location) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try Exact.len(base.iterator) }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt { try Exact.len(base.iterator, at: location) }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Back.Bound0.Item? {
        try base.nth(index)
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Back.Bound0.Item? {
        try base.nthBack(index)
    }
    override func ownRfindImpl(
        _ predicate: (Back.Bound0.Item) throws(Panic) -> Swift.Bool, at location: Location
    ) throws(Panic) -> Back.Bound0.Item?? {
        try base.ownRfind(predicate, at: location)
    }
    override func countImpl() throws(Panic) -> Swift.UInt { try base.count() }
    override func lastImpl() throws(Panic) -> Back.Bound0.Item? { try base.last() }
    override func countImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try base.count(at: location)
    }
    override func lastImpl(at location: Location) throws(Panic) -> Back.Bound0.Item? {
        try base.last(at: location)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try base.fold(initial, folder)
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try base.tryFold(initial, folder)
    }
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try base.rfold(initial, folder)
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try base.tryRfold(initial, folder)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try base.fold(initial, at: location, folder)
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try base.tryFold(initial, at: location, folder)
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Back.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try base.tryRfold(initial, at: location, folder)
    }
    override func forEachImpl(
        _ visitor: (Back.Bound0.Item) throws(Panic) -> Void
    ) throws(Panic) {
        try base.forEach(visitor)
    }
}

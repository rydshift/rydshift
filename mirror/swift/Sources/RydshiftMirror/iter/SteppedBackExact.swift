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
    override func nextImpl() throws(Panic) -> Back.Bound0.Item? { try base.next() }
    override func nextBackImpl() throws(Panic) -> Back.Bound0.Item? { try base.nextBack() }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try base.sizeHint() }
    override func lenImpl() throws(Panic) -> Swift.UInt { try Exact.len(base.iterator) }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Back.Bound0.Item? {
        try base.nth(index)
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Back.Bound0.Item? {
        try base.nthBack(index)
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
    override func forEachImpl(
        _ visitor: (Back.Bound0.Item) throws(Panic) -> Void
    ) throws(Panic) {
        try base.forEach(visitor)
    }
}

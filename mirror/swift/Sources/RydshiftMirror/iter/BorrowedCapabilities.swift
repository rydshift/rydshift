// Iterators behind `&mut` that preserve the capabilities Rust forwards for `&mut I`.

/// An iterator behind `&mut`, stepped through its `Iterator` witness.
public class BorrowedCapable<Witness: IteratorWitness>: Iter<Witness.Item> {
    let place: MutRef<Witness.Value>

    public init(_ place: MutRef<Witness.Value>) {
        self.place = place
    }

    override var programIterator: Any? { place }

    override func nextImpl() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try Witness.sizeHint(place.value) }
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
}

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
}

/// An exact-size iterator behind `&mut`.
public final class BorrowedExact<Witness: ExactSizeIteratorWitness>:
    BorrowedCapable<Witness.Bound0>
{
    override func lenImpl() throws(Panic) -> Swift.UInt { try Witness.len(place.value) }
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
    override func lenImpl() throws(Panic) -> Swift.UInt { try Exact.len(place.value) }
}

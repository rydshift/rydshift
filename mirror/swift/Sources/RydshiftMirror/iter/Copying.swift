/// An adapter whose operation is represented by `source`, while its own type and `Debug` remain
/// distinct from that source's.
public class CopyingIter<Item>: Iter<Item> {
    var source: Iter<Item>

    init(_ source: Iter<Item>) {
        self.source = source
    }

    override func discardImpl(_ item: Item) throws(Panic) { try source.discard(item) }
    override func nextImpl() throws(Panic) -> Item? { try source.next() }
    override func nextBackImpl() throws(Panic) -> Item? { try source.nextBack() }
    override func nextBackImpl(at location: Location) throws(Panic) -> Item? {
        try source.nextBack(at: location)
    }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint() }
    override func dropImpl() throws(Panic) { try source.drop() }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len() }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override var accessImpl: Access { source.access }
    override var sideEffectsImpl: Swift.Bool { source.sideEffects }
    /// `InPlaceIterable`, as `Copied` and `Cloned` are of what they adapt.
    override var inPlaceImpl: VecBuffer? { source.inPlace }
    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        try source.item(at: index)
    }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBy(count)
    }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count)
    }
    override func advanceBackByImpl(_ count: Swift.UInt, at location: Location) throws(Panic)
        -> Swift.UInt
    {
        try source.advanceBackBy(count, at: location)
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try source.nthBack(index)
    }
    override func countImpl() throws(Panic) -> Swift.UInt { try source.count() }
    override func countImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try source.count(at: location)
    }
    override func lastImpl() throws(Panic) -> Item? { try source.last() }
    override func lastImpl(at location: Location) throws(Panic) -> Item? {
        try source.last(at: location)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, folder)
    }
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, folder)
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, folder)
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, folder)
    }
}

public final class CopiedIter<Item>: CopyingIter<Item> {}

public final class ClonedIter<Item>: CopyingIter<Item> {
    var mapped: MapIter<Item, Item>

    init(_ mapped: MapIter<Item, Item>) {
        self.mapped = mapped
        super.init(mapped)
    }
}

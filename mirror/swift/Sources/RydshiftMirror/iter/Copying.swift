/// An adapter whose operation is represented by `source`, while its own type and `Debug` remain
/// distinct from that source's.
public class CopyingIter<Item>: Iter<Item> {
    let source: Iter<Item>

    init(_ source: Iter<Item>) {
        self.source = source
    }

    override func discard(_ item: Item) throws(Panic) { try source.discard(item) }
    override public func next() throws(Panic) -> Item? { try source.next() }
    override public func nextBack() throws(Panic) -> Item? { try source.nextBack() }
    override public func nextBack(at location: Location) throws(Panic) -> Item? {
        try source.nextBack(at: location)
    }
    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func drop() throws(Panic) { try source.drop() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
    override public var trustedLen: Swift.Bool { source.trustedLen }
    override public var access: Access { source.access }
    override public var sideEffects: Swift.Bool { source.sideEffects }
    /// `InPlaceIterable`, as `Copied` and `Cloned` are of what they adapt.
    override var inPlace: VecBuffer? { source.inPlace }
    override public func item(at index: Swift.UInt) throws(Panic) -> Item {
        try source.item(at: index)
    }
    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBy(count)
    }
    override public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count)
    }
    override public func advanceBackBy(_ count: Swift.UInt, at location: Location) throws(Panic)
        -> Swift.UInt
    {
        try source.advanceBackBy(count, at: location)
    }
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }
    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        try source.nthBack(index)
    }
    override public func count() throws(Panic) -> Swift.UInt { try source.count() }
    override public func count(at location: Location) throws(Panic) -> Swift.UInt {
        try source.count(at: location)
    }
    override public func last() throws(Panic) -> Item? { try source.last() }
    override public func last(at location: Location) throws(Panic) -> Item? {
        try source.last(at: location)
    }
    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, folder)
    }
    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, folder)
    }
    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, folder)
    }
    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, folder)
    }
}

public final class CopiedIter<Item>: CopyingIter<Item> {}

public final class ClonedIter<Item>: CopyingIter<Item> {
    let mapped: MapIter<Item, Item>

    init(_ mapped: MapIter<Item, Item>) {
        self.mapped = mapped
        super.init(mapped)
    }
}

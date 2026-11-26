// An iterator crossing a call to generic code that holds what it yields otherwise than the caller
// does, as a closure the callee takes as a function: the same iterator, each item crossed as it is
// given and crossed back where the standard library hands it back or drops it. Crossing a value
// calls nothing of the program's, so each method is the source's own, from where Rust calls it.

/// The view an iterator written as the runtime's `Iter` crosses as: every method the source's, its
/// items crossed toward this side, and each it drops crossed back first.
public final class CrossedIter<Source, Item>: Iter<Item> {
    let source: Iter<Source>
    let toward: (Source) -> Item
    let back: (Item) -> Source

    init(_ source: Iter<Source>, _ toward: @escaping (Source) -> Item, _ back: @escaping (Item) -> Source) {
        self.source = source
        self.toward = toward
        self.back = back
    }

    func crossed(_ item: Source?) -> Item? { item.map(toward) }

    override func discardImpl(_ item: Item) throws(Panic) { try source.discard(back(item)) }
    override func dropImpl() throws(Panic) { try source.drop() }
    override func nextImpl() throws(Panic) -> Item? { crossed(try source.next()) }
    override func nextImpl(at location: Location) throws(Panic) -> Item? { crossed(try source.next(at: location)) }
    override func nextBackImpl() throws(Panic) -> Item? { crossed(try source.nextBack()) }
    override func nextBackImpl(at location: Location) throws(Panic) -> Item? {
        crossed(try source.nextBack(at: location))
    }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint() }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try source.sizeHint(at: location) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len() }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt { try source.len(at: location) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source.isEmpty() }
    override func isEmptyImpl(at location: Location) throws(Panic) -> Swift.Bool { try source.isEmpty(at: location) }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override var heldItems: [Item]? { source.heldItems?.map(toward) }
    override var inPlaceImpl: VecBuffer? { source.inPlace }
    override var accessImpl: Access { source.access }
    override var sideEffectsImpl: Swift.Bool { source.sideEffects }
    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item { toward(try source.item(at: index)) }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBy(count) }
    override func advanceByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        try source.advanceBy(count, at: location)
    }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBackBy(count) }
    override func advanceBackByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count, at: location)
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? { crossed(try source.nth(index)) }
    override func nthImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        crossed(try source.nth(index, at: location))
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? { crossed(try source.nthBack(index)) }
    override func nthBackImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        crossed(try source.nthBack(index, at: location))
    }
    override func countImpl() throws(Panic) -> Swift.UInt { try source.count() }
    override func countImpl(at location: Location) throws(Panic) -> Swift.UInt { try source.count(at: location) }
    override func lastImpl() throws(Panic) -> Item? { crossed(try source.last()) }
    override func lastImpl(at location: Location) throws(Panic) -> Item? { crossed(try source.last(at: location)) }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, { (accumulated: Accumulated, item: Source) throws(Panic) in try folder(accumulated, toward(item)) })
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, at: location, { (accumulated: Accumulated, item: Source) throws(Panic) in try folder(accumulated, toward(item)) })
    }
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, { (accumulated: Accumulated, item: Source) throws(Panic) in try folder(accumulated, toward(item)) })
    }
    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, at: location, { (accumulated: Accumulated, item: Source) throws(Panic) in try folder(accumulated, toward(item)) })
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, { (accumulated: Accumulated, item: Source) throws(Panic) in try folder(accumulated, toward(item)) })
    }
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, at: location, { (accumulated: Accumulated, item: Source) throws(Panic) in try folder(accumulated, toward(item)) })
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, { (accumulated: Accumulated, item: Source) throws(Panic) in try folder(accumulated, toward(item)) })
    }
    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, at: location, { (accumulated: Accumulated, item: Source) throws(Panic) in try folder(accumulated, toward(item)) })
    }
    override func forEachImpl(_ visitor: (Item) throws(Panic) -> Void) throws(Panic) {
        try source.forEach { (item: Source) throws(Panic) in try visitor(toward(item)) }
    }
    override func forEachImpl(_ visitor: (Item) throws(Panic) -> Void, at location: Location) throws(Panic) {
        try source.forEach({ (item: Source) throws(Panic) in try visitor(toward(item)) }, at: location)
    }
}

/// What a crossing `crossedItems` made reaches the iterator it crosses through, whatever either
/// side holds as its items.
protocol CrossingSource {
    var crossingSource: Any { get }
}

extension CrossedIter: CrossingSource {
    var crossingSource: Any { source }
}

extension Iter {
    /// This iterator, each item crossed to the other side of a generic call by `toward` as it is
    /// given, and back by `back` where it is handed back: as the code the view is handed to
    /// crosses an item it holds alone, as one a bound's witness drops.
    public func crossedItems<Other>(
        _ toward: @escaping (Item) -> Other, _ back: @escaping (Other) -> Item
    ) -> Iter<Other> {
        CrossedViews.register(Item.self, Other.self, toward)
        CrossedViews.register(Other.self, Item.self, back)
        return CrossedIter(self, toward, back)
    }

    /// The iterator this one, which `crossedItems` made, is the crossing of, as the side that
    /// made it holds it: what generic code gives back of an iterator it was handed as a view is
    /// the caller's own, stepped as the callee stepped the view.
    public func uncrossed<Original>(_ original: Original.Type) -> Original {
        guard let crossing = self as? any CrossingSource,
            let source = crossing.crossingSource as? Original
        else {
            fatalError("rydshift: an iterator generic code gives back is no crossing of one it was handed")
        }
        return source
    }

    /// `made`, this iterator's crossing, dropping each item as this one drops it, crossed back,
    /// and the closure this one holds, as it would.
    func crossedDrops<Other>(_ made: Iter<Other>, _ back: @escaping (Other) -> Item) {
        if let dropItem {
            made.dropItem = { (item: Other) throws(Panic) in try dropItem(back(item)) }
        }
        made.closureDrop = closureDrop
    }
}

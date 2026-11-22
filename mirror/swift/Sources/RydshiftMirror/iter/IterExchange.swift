// An iterator remains the object a mutable reference names while its erased contents change.

extension Iter {
    public func replace(with other: Iter<Item>) -> Iter<Item> {
        let previous = exchange ?? ExchangedIter(self)
        exchange = other
        return previous
    }

    /// `mem::swap` of two iterators: what each holds, field by field where both are of a class
    /// the runtime holds as its own, which its methods read; their erased contents otherwise.
    public func swap(with other: Iter<Item>) {
        if self === other { return }
        if let precise = self as? PreciselyExchanged, precise.swapPrecisely(with: other) { return }
        let previous = exchange ?? ExchangedIter(self)
        let otherPrevious = other.exchange ?? ExchangedIter(other)
        exchange = otherPrevious
        other.exchange = previous
    }

    public func next() throws(Panic) -> Item? {
        if let exchange { return try exchange.next() }
        return try nextImpl()
    }

    /// `next` where the standard library calls it, as is each `at` below.
    public func next(at location: Location) throws(Panic) -> Item? {
        if let exchange { return try exchange.next(at: location) }
        return try nextImpl(at: location)
    }

    public func nextBack() throws(Panic) -> Item? {
        if let exchange { return try exchange.nextBack() }
        return try nextBackImpl()
    }

    public func nextBack(at location: Location) throws(Panic) -> Item? {
        if let exchange { return try exchange.nextBack(at: location) }
        return try nextBackImpl(at: location)
    }

    public func sizeHint() throws(Panic) -> SizeHint {
        if let exchange { return try exchange.sizeHint() }
        return try sizeHintImpl()
    }

    /// `size_hint` where the standard library calls it.
    public func sizeHint(at location: Location) throws(Panic) -> SizeHint {
        if let exchange { return try exchange.sizeHint(at: location) }
        return try sizeHintImpl(at: location)
    }

    public func drop() throws(Panic) {
        if let exchange {
            self.exchange = nil
            return try exchange.drop()
        }
        try dropImpl()
    }

    func discard(_ item: Item) throws(Panic) {
        if let exchange { return try exchange.discard(item) }
        try discardImpl(item)
    }

    public func len() throws(Panic) -> Swift.UInt {
        if let exchange { return try exchange.len() }
        return try lenImpl()
    }

    /// `len` where the standard library calls it.
    public func len(at location: Location) throws(Panic) -> Swift.UInt {
        if let exchange { return try exchange.len(at: location) }
        return try lenImpl(at: location)
    }

    public func isEmpty() throws(Panic) -> Swift.Bool {
        if let exchange { return try exchange.isEmpty() }
        return try isEmptyImpl()
    }

    public func isEmpty(at location: Location) throws(Panic) -> Swift.Bool {
        if let exchange { return try exchange.isEmpty(at: location) }
        return try isEmptyImpl(at: location)
    }

    public var trustedLen: Swift.Bool { exchange?.trustedLen ?? trustedLenImpl }
    var inPlace: VecBuffer? {
        if let exchange { return exchange.inPlace }
        return inPlaceImpl
    }
    public var access: Access { exchange?.access ?? accessImpl }
    public var sideEffects: Swift.Bool { exchange?.sideEffects ?? sideEffectsImpl }

    public func item(at index: Swift.UInt) throws(Panic) -> Item {
        if let exchange { return try exchange.item(at: index) }
        return try itemImpl(at: index)
    }

    public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if let exchange { return try exchange.advanceBy(count) }
        return try advanceByImpl(count)
    }

    public func advanceBy(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        if let exchange { return try exchange.advanceBy(count, at: location) }
        return try advanceByImpl(count, at: location)
    }

    public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if let exchange { return try exchange.advanceBackBy(count) }
        return try advanceBackByImpl(count)
    }

    public func advanceBackBy(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        if let exchange { return try exchange.advanceBackBy(count, at: location) }
        return try advanceBackByImpl(count, at: location)
    }

    public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        if let exchange { return try exchange.nth(index) }
        return try nthImpl(index)
    }

    public func nth(_ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        if let exchange { return try exchange.nth(index, at: location) }
        return try nthImpl(index, at: location)
    }

    public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        if let exchange { return try exchange.nthBack(index) }
        return try nthBackImpl(index)
    }

    public func nthBack(_ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        if let exchange { return try exchange.nthBack(index, at: location) }
        return try nthBackImpl(index, at: location)
    }

    public func count() throws(Panic) -> Swift.UInt {
        if let exchange { return try exchange.count() }
        return try countImpl()
    }

    public func count(at location: Location) throws(Panic) -> Swift.UInt {
        if let exchange { return try exchange.count(at: location) }
        return try countImpl(at: location)
    }

    public func last() throws(Panic) -> Item? {
        if let exchange { return try exchange.last() }
        return try lastImpl()
    }

    public func last(at location: Location) throws(Panic) -> Item? {
        if let exchange { return try exchange.last(at: location) }
        return try lastImpl(at: location)
    }

    public func copied() -> CopiedIter<Item> {
        exchange?.copied() ?? copiedImpl()
    }

    public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if let exchange { return try exchange.fold(initial, folder) }
        return try foldImpl(initial, folder)
    }

    public func forEach(_ visitor: (Item) throws(Panic) -> Void) throws(Panic) {
        if let exchange { return try exchange.forEach(visitor) }
        try forEachImpl(visitor)
    }

    /// `for_each` where the standard library calls it, which an impl's own that tracks its caller
    /// reports.
    public func forEach(_ visitor: (Item) throws(Panic) -> Void, at location: Location) throws(Panic) {
        if let exchange { return try exchange.forEach(visitor, at: location) }
        try forEachImpl(visitor, at: location)
    }

    public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if let exchange { return try exchange.rfold(initial, folder) }
        return try rfoldImpl(initial, folder)
    }

    public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        if let exchange { return try exchange.tryFold(initial, folder) }
        return try tryFoldImpl(initial, folder)
    }

    public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        if let exchange { return try exchange.tryRfold(initial, folder) }
        return try tryRfoldImpl(initial, folder)
    }

    /// `fold` where the standard library calls it.
    public func fold<Accumulated>(
        _ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if let exchange { return try exchange.fold(initial, at: location, folder) }
        return try foldImpl(initial, at: location, folder)
    }

    /// `try_fold` where the standard library calls it.
    public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        if let exchange { return try exchange.tryFold(initial, at: location, folder) }
        return try tryFoldImpl(initial, at: location, folder)
    }

    /// `try_rfold` where the standard library calls it.
    public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        if let exchange { return try exchange.tryRfold(initial, at: location, folder) }
        return try tryRfoldImpl(initial, at: location, folder)
    }

    /// `rfold` where the standard library calls it.
    public func rfold<Accumulated>(
        _ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if let exchange { return try exchange.rfold(initial, at: location, folder) }
        return try rfoldImpl(initial, at: location, folder)
    }
}

/// The old contents of an iterator whose stable object now holds another iterator: every method
/// its contents answer, as they answered it.
private final class ExchangedIter<Item>: Iter<Item> {
    let source: Iter<Item>

    init(_ source: Iter<Item>) {
        self.source = source
    }

    func original<Result>(_ body: () -> Result) -> Result {
        let exchange = source.exchange
        source.exchange = nil
        defer { source.exchange = exchange }
        return body()
    }

    func originalThrowing<Result>(_ body: () throws(Panic) -> Result) throws(Panic) -> Result {
        let exchange = source.exchange
        source.exchange = nil
        defer { source.exchange = exchange }
        return try body()
    }

    override func dropImpl() throws(Panic) { try originalThrowing { () throws(Panic) in try source.dropImpl() } }
    override func discardImpl(_ item: Item) throws(Panic) {
        try originalThrowing { () throws(Panic) in try source.discardImpl(item) }
    }
    override var trustedLenImpl: Swift.Bool { original { source.trustedLenImpl } }
    override var programIterator: Any? { original { source.programIterator } }
    override var heldItems: [Item]? { original { source.heldItems } }
    override var inPlaceImpl: VecBuffer? { original { source.inPlaceImpl } }
    override var accessImpl: Access { original { source.accessImpl } }
    override var sideEffectsImpl: Swift.Bool { original { source.sideEffectsImpl } }
    override func copiedImpl() -> CopiedIter<Item> { original { source.copiedImpl() } }
    override func nextImpl() throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.nextImpl() }
    }
    override func nextImpl(at location: Location) throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.nextImpl(at: location) }
    }
    override func nextBackImpl() throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.nextBackImpl() }
    }
    override func nextBackImpl(at location: Location) throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.nextBackImpl(at: location) }
    }
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        try originalThrowing { () throws(Panic) -> SizeHint in try source.sizeHintImpl() }
    }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint {
        try originalThrowing { () throws(Panic) -> SizeHint in try source.sizeHintImpl(at: location) }
    }
    override func lenImpl() throws(Panic) -> Swift.UInt {
        try originalThrowing { () throws(Panic) -> Swift.UInt in try source.lenImpl() }
    }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try originalThrowing { () throws(Panic) -> Swift.UInt in try source.lenImpl(at: location) }
    }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool {
        try originalThrowing { () throws(Panic) -> Swift.Bool in try source.isEmptyImpl() }
    }
    override func isEmptyImpl(at location: Location) throws(Panic) -> Swift.Bool {
        try originalThrowing { () throws(Panic) -> Swift.Bool in try source.isEmptyImpl(at: location) }
    }
    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        try originalThrowing { () throws(Panic) -> Item in try source.itemImpl(at: index) }
    }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try originalThrowing { () throws(Panic) -> Swift.UInt in try source.advanceByImpl(count) }
    }
    override func advanceByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        try originalThrowing { () throws(Panic) -> Swift.UInt in try source.advanceByImpl(count, at: location) }
    }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try originalThrowing { () throws(Panic) -> Swift.UInt in try source.advanceBackByImpl(count) }
    }
    override func advanceBackByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        try originalThrowing { () throws(Panic) -> Swift.UInt in try source.advanceBackByImpl(count, at: location) }
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.nthImpl(index) }
    }
    override func nthImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.nthImpl(index, at: location) }
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.nthBackImpl(index) }
    }
    override func nthBackImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.nthBackImpl(index, at: location) }
    }
    override func countImpl() throws(Panic) -> Swift.UInt {
        try originalThrowing { () throws(Panic) -> Swift.UInt in try source.countImpl() }
    }
    override func countImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try originalThrowing { () throws(Panic) -> Swift.UInt in try source.countImpl(at: location) }
    }
    override func lastImpl() throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.lastImpl() }
    }
    override func lastImpl(at location: Location) throws(Panic) -> Item? {
        try originalThrowing { () throws(Panic) -> Item? in try source.lastImpl(at: location) }
    }
    override func forEachImpl(_ visitor: (Item) throws(Panic) -> Void) throws(Panic) {
        try originalThrowing { () throws(Panic) -> Void in try source.forEachImpl(visitor) }
    }
    override func forEachImpl(_ visitor: (Item) throws(Panic) -> Void, at location: Location) throws(Panic) {
        try originalThrowing { () throws(Panic) -> Void in try source.forEachImpl(visitor, at: location) }
    }
    override func foldImpl<Accumulated>(_ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated {
        try originalThrowing { () throws(Panic) -> Accumulated in try source.foldImpl(initial, folder) }
    }
    override func foldImpl<Accumulated>(_ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated {
        try originalThrowing { () throws(Panic) -> Accumulated in try source.foldImpl(initial, at: location, folder) }
    }
    override func rfoldImpl<Accumulated>(_ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated {
        try originalThrowing { () throws(Panic) -> Accumulated in try source.rfoldImpl(initial, folder) }
    }
    override func rfoldImpl<Accumulated>(_ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated {
        try originalThrowing { () throws(Panic) -> Accumulated in try source.rfoldImpl(initial, at: location, folder) }
    }
    override func tryFoldImpl<Accumulated, Stop>(_ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>) throws(Panic) -> Flow<Accumulated, Stop> {
        try originalThrowing { () throws(Panic) -> Flow<Accumulated, Stop> in try source.tryFoldImpl(initial, folder) }
    }
    override func tryFoldImpl<Accumulated, Stop>(_ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>) throws(Panic) -> Flow<Accumulated, Stop> {
        try originalThrowing { () throws(Panic) -> Flow<Accumulated, Stop> in try source.tryFoldImpl(initial, at: location, folder) }
    }
    override func tryRfoldImpl<Accumulated, Stop>(_ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>) throws(Panic) -> Flow<Accumulated, Stop> {
        try originalThrowing { () throws(Panic) -> Flow<Accumulated, Stop> in try source.tryRfoldImpl(initial, folder) }
    }
    override func tryRfoldImpl<Accumulated, Stop>(_ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>) throws(Panic) -> Flow<Accumulated, Stop> {
        try originalThrowing { () throws(Panic) -> Flow<Accumulated, Stop> in try source.tryRfoldImpl(initial, at: location, folder) }
    }
    override func ownTryForEachImpl<Stop>(_ visitor: (Item) throws(Panic) -> Flow<Void, Stop>) throws(Panic) -> Flow<Void, Stop>? {
        try originalThrowing { () throws(Panic) -> Flow<Void, Stop>? in try source.ownTryForEachImpl(visitor) }
    }
    override func ownTryFindImpl<Stop>(_ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>) throws(Panic) -> Flow<Item?, Stop>? {
        try originalThrowing { () throws(Panic) -> Flow<Item?, Stop>? in try source.ownTryFindImpl(predicate) }
    }
    override func ownTryReduceImpl<Stop>(_ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>) throws(Panic) -> Flow<Item?, Stop>? {
        try originalThrowing { () throws(Panic) -> Flow<Item?, Stop>? in try source.ownTryReduceImpl(reducer) }
    }
    override func ownAnyImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try originalThrowing { () throws(Panic) -> Swift.Bool? in try source.ownAnyImpl(predicate) }
    }
    override func ownAnyImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try originalThrowing { () throws(Panic) -> Swift.Bool? in try source.ownAnyImpl(predicate, at: location) }
    }
    override func ownAllImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try originalThrowing { () throws(Panic) -> Swift.Bool? in try source.ownAllImpl(predicate) }
    }
    override func ownAllImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try originalThrowing { () throws(Panic) -> Swift.Bool? in try source.ownAllImpl(predicate, at: location) }
    }
    override func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item?? {
        try originalThrowing { () throws(Panic) -> Item?? in try source.ownFindImpl(predicate) }
    }
    override func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        try originalThrowing { () throws(Panic) -> Item?? in try source.ownFindImpl(predicate, at: location) }
    }
    override func ownRfindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        try originalThrowing { () throws(Panic) -> Item?? in try source.ownRfindImpl(predicate, at: location) }
    }
    override func ownPositionImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt?? {
        try originalThrowing { () throws(Panic) -> Swift.UInt?? in try source.ownPositionImpl(predicate) }
    }
    override func ownFindMapImpl<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped?? {
        try originalThrowing { () throws(Panic) -> Mapped?? in try source.ownFindMapImpl(mapper) }
    }
    override func ownFindMapImpl<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?, at location: Location) throws(Panic) -> Mapped?? {
        try originalThrowing { () throws(Panic) -> Mapped?? in try source.ownFindMapImpl(mapper, at: location) }
    }
    override func ownReduceImpl(_ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item?? {
        try originalThrowing { () throws(Panic) -> Item?? in try source.ownReduceImpl(reducer) }
    }
    override func ownReduceImpl(_ reducer: (Item, Item) throws(Panic) -> Item, at location: Location) throws(Panic) -> Item?? {
        try originalThrowing { () throws(Panic) -> Item?? in try source.ownReduceImpl(reducer, at: location) }
    }
    override func ownMaxByImpl(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item?? {
        try originalThrowing { () throws(Panic) -> Item?? in try source.ownMaxByImpl(compare) }
    }
    override func ownMinByImpl(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item?? {
        try originalThrowing { () throws(Panic) -> Item?? in try source.ownMinByImpl(compare) }
    }
}

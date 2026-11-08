// The adapters of `Iterator` over one iterator, each stepping it through the methods Rust's
// steps it through.

public final class MapIter<Source, Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Source>
    var mapper: (Source) throws(Panic) -> Item
    var trackedMapper: ((Source, Location) throws(Panic) -> Item)?
    var remaking: Owning<Source, Item>?

    init(_ source: Iter<Source>, _ mapper: @escaping (Source) throws(Panic) -> Item) {
        self.source = source
        self.mapper = mapper
        trackedMapper = nil
        remaking = nil
    }

    init(
        _ source: Iter<Source>,
        tracked mapper: @escaping (Source, Location) throws(Panic) -> Item
    ) {
        self.source = source
        self.mapper = { (value: Source) throws(Panic) in
            try mapper(value, StdLocations.current.iterators.clonedOptionClone)
        }
        trackedMapper = mapper
        remaking = nil
    }

    init(_ source: Iter<Source>, _ remaking: Owning<Source, Item>) {
        self.source = source
        mapper = { (value: Source) throws(Panic) in try remaking.call(value) }
        trackedMapper = nil
        self.remaking = remaking
    }

    func mapped(_ value: Source, at location: Location) throws(Panic) -> Item {
        if let trackedMapper { return try trackedMapper(value, location) }
        return try mapper(value)
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        return try mapped(value, at: StdLocations.current.iterators.clonedOptionClone)
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        guard let value = try source.nextBack() else { return nil }
        return try mapped(value, at: StdLocations.current.iterators.clonedOptionClone)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint() }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len() }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override var accessImpl: Access { source.access }
    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        try mapped(
            try source.item(at: index), at: StdLocations.current.iterators.clonedItemClone)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedFoldClone))
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedRfoldClone))
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedTryFoldClone))
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedTryFoldClone))
        }
    }
}

/// `filter`: its `next` is the source's `find`.
public final class FilterIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Item>
    var predicate: (Item) throws(Panic) -> Swift.Bool
    var remaking: Owning<Item, Swift.Bool>?

    init(_ source: Iter<Item>, _ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) {
        self.source = source
        self.predicate = predicate
        remaking = nil
    }

    init(_ source: Iter<Item>, _ remaking: Owning<Item, Swift.Bool>) {
        self.source = source
        predicate = { (value: Item) throws(Panic) in try remaking.call(value) }
        self.remaking = remaking
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? { try source.find(predicate) }
    override func nextBackImpl() throws(Panic) -> Item? { try source.rfind(predicate) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }

    /// As Rust's: a sum of whether each item passes, which overflows where a sum of `usize` does.
    override func countImpl() throws(Panic) -> Swift.UInt {
        try source.fold(0) { (counted: Swift.UInt, item: Item) throws(Panic) in
            try discarding(item) { () throws(Panic) in
                try Integer<Swift.UInt>.add(
                    counted, try predicate(item) ? 1 : 0,
                    at: StdLocations.current.iterators.integerSumUsizeOverflow)
            }
        }
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : accumulated
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : accumulated
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : .proceed(accumulated)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : .proceed(accumulated)
        }
    }
}

/// `filter_map`: its `next` is the source's `find_map`.
public final class FilterMapIter<Source, Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Source>
    var mapper: (Source) throws(Panic) -> Item?
    var remaking: Owning<Source, Item?>?

    init(_ source: Iter<Source>, _ mapper: @escaping (Source) throws(Panic) -> Item?) {
        self.source = source
        self.mapper = mapper
        remaking = nil
    }

    init(_ source: Iter<Source>, _ remaking: Owning<Source, Item?>) {
        self.source = source
        mapper = { (value: Source) throws(Panic) in try remaking.call(value) }
        self.remaking = remaking
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? { try source.findMap(mapper) }

    override func nextBackImpl() throws(Panic) -> Item? {
        let found: Flow<Void, Item> = try source.tryRfold(()) { (_: Void, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .proceed(()) }
            return .stop(mapped)
        }
        guard case .stop(let mapped) = found else { return nil }
        return mapped
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return accumulated }
            return try folder(accumulated, mapped)
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return accumulated }
            return try folder(accumulated, mapped)
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .proceed(accumulated) }
            return try folder(accumulated, mapped)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .proceed(accumulated) }
            return try folder(accumulated, mapped)
        }
    }
}

/// `map_while`, and what `scan` steps, through a closure handed its state.
public final class MapWhileIter<Source, Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    let source: Iter<Source>
    let mapper: (Source) throws(Panic) -> Item?
    let remaking: Owning<Source, Item?>?

    init(_ source: Iter<Source>, _ mapper: @escaping (Source) throws(Panic) -> Item?) {
        self.source = source
        self.mapper = mapper
        remaking = nil
    }

    init(_ source: Iter<Source>, _ remaking: Owning<Source, Item?>) {
        self.source = source
        mapper = { (value: Source) throws(Panic) in try remaking.call(value) }
        self.remaking = remaking
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        return try mapper(value)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryFold(initial) {
            (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .stop(.proceed(accumulated)) }
            switch try folder(accumulated, mapped) {
            case .proceed(let folded): return .proceed(folded)
            case .stop(let stop): return .stop(.stop(stop))
            }
        }
        switch flow {
        case .proceed(let accumulated): return .proceed(accumulated)
        case .stop(let inner): return inner
        }
    }

    /// As Rust's: a `try_fold` that cannot stop.
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
}

/// `rev`: each method of the source from its other end.
public final class RevIter<Item>: Iter<Item> {
    var source: Iter<Item>

    init(_ source: Iter<Item>) {
        self.source = source
    }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try source.drop()
    }

    override func nextImpl() throws(Panic) -> Item? { try source.nextBack() }
    override func nextBackImpl() throws(Panic) -> Item? { try source.next() }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint() }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len() }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBackBy(count) }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBy(count) }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nthBack(index) }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, folder)
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, folder)
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, folder)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, folder)
    }
}

/// `fuse`: the iterator until it ends, let go of then, and nothing after.
public final class FuseIter<Item>: Iter<Item> {
    var source: Iter<Item>?
    /// What its type is, whatever it holds now.
    var trusted: Swift.Bool
    var reading: Access
    var effects: Swift.Bool
    /// Whether it fuses a `FusedIterator`, which Rust's keeps and asks again once it ends.
    var keeps: Swift.Bool

    init(_ source: Iter<Item>, keeps: Swift.Bool) {
        self.source = source
        trusted = source.trustedLen
        reading = source.access
        effects = source.sideEffects
        self.keeps = keeps
    }

    /// A clone's: the clone of what `original` adapts while it still does.
    init(_ source: Iter<Item>?, as original: FuseIter<Item>) {
        self.source = source
        trusted = original.trusted
        reading = original.reading
        effects = original.effects
        keeps = original.keeps
    }

    /// `and_then_or_clear`: what `step` gives of the source, which is let go of once it gives
    /// nothing.
    private func stepped(_ step: (Iter<Item>) throws(Panic) -> Item?) throws(Panic) -> Item? {
        guard let running = source else { return nil }
        if let value = try step(running) { return value }
        try clear(running)
        return nil
    }

    /// Lets go of the ended source, unless it is fused and kept.
    private func clear(_ running: Iter<Item>) throws(Panic) {
        if keeps { return }
        source = nil
        try running.drop()
    }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try source?.drop()
    }

    override func nextImpl() throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in try running.next() }
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in try running.nextBack() }
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in try running.nth(index) }
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in try running.nthBack(index) }
    }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard let running = source else { return count }
        let left = try running.advanceBy(count)
        if left != 0 { try clear(running) }
        return left
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source?.sizeHint() ?? (0, 0) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source?.len() ?? 0 }
    override var trustedLenImpl: Swift.Bool { trusted }
    override var accessImpl: Access { reading }
    override var sideEffectsImpl: Swift.Bool { effects }

    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        guard let running = source else { fatalError("an item read by position of an ended fuse") }
        return try running.item(at: index)
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        try source?.count(at: StdLocations.current.iterators.fuseCountSource) ?? 0
    }
    override func lastImpl() throws(Panic) -> Item? {
        try source?.last(at: StdLocations.current.iterators.fuseLastSource)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let running = source else { return initial }
        return try running.fold(initial, folder)
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let running = source else { return initial }
        return try running.rfold(initial, folder)
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let running = source else { return .proceed(initial) }
        let flow = try running.tryFold(initial, folder)
        if case .proceed = flow { try clear(running) }
        return flow
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let running = source else { return .proceed(initial) }
        let flow = try running.tryRfold(initial, folder)
        if case .proceed = flow { try clear(running) }
        return flow
    }
}

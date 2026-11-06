// The adapters of `Iterator` over one iterator, each stepping it through the methods Rust's
// steps it through.

public final class MapIter<Source, Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlace: VecBuffer? { source.inPlace }

    let source: Iter<Source>
    let mapper: (Source) throws(Panic) -> Item
    let trackedMapper: ((Source, Location) throws(Panic) -> Item)?
    let remaking: Owning<Source, Item>?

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
    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override public func next() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        return try mapped(value, at: StdLocations.current.iterators.clonedOptionClone)
    }

    override public func nextBack() throws(Panic) -> Item? {
        guard let value = try source.nextBack() else { return nil }
        return try mapped(value, at: StdLocations.current.iterators.clonedOptionClone)
    }

    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
    override public var trustedLen: Swift.Bool { source.trustedLen }
    override public var access: Access { source.access }
    override public func item(at index: Swift.UInt) throws(Panic) -> Item {
        try mapped(
            try source.item(at: index), at: StdLocations.current.iterators.clonedItemClone)
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedFoldClone))
        }
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedRfoldClone))
        }
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedTryFoldClone))
        }
    }

    override public func tryRfold<Accumulated, Stop>(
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
    override var inPlace: VecBuffer? { source.inPlace }

    let source: Iter<Item>
    let predicate: (Item) throws(Panic) -> Swift.Bool
    let remaking: Owning<Item, Swift.Bool>?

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
    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override public func next() throws(Panic) -> Item? { try source.find(predicate) }
    override public func nextBack() throws(Panic) -> Item? { try source.rfind(predicate) }
    override public func sizeHint() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }

    /// As Rust's: a sum of whether each item passes, which overflows where a sum of `usize` does.
    override public func count() throws(Panic) -> Swift.UInt {
        try source.fold(0) { (counted: Swift.UInt, item: Item) throws(Panic) in
            try discarding(item) { () throws(Panic) in
                try Integer<Swift.UInt>.add(
                    counted, try predicate(item) ? 1 : 0,
                    at: StdLocations.current.iterators.integerSumUsizeOverflow)
            }
        }
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : accumulated
        }
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : accumulated
        }
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : .proceed(accumulated)
        }
    }

    override public func tryRfold<Accumulated, Stop>(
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
    override var inPlace: VecBuffer? { source.inPlace }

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
    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override public func next() throws(Panic) -> Item? { try source.findMap(mapper) }

    override public func nextBack() throws(Panic) -> Item? {
        let found: Flow<Void, Item> = try source.tryRfold(()) { (_: Void, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .proceed(()) }
            return .stop(mapped)
        }
        guard case .stop(let mapped) = found else { return nil }
        return mapped
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return accumulated }
            return try folder(accumulated, mapped)
        }
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return accumulated }
            return try folder(accumulated, mapped)
        }
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .proceed(accumulated) }
            return try folder(accumulated, mapped)
        }
    }

    override public func tryRfold<Accumulated, Stop>(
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
    override var inPlace: VecBuffer? { source.inPlace }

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
    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override public func next() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        return try mapper(value)
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }

    override public func tryFold<Accumulated, Stop>(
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
    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }
}

/// `rev`: each method of the source from its other end.
public final class RevIter<Item>: Iter<Item> {
    let source: Iter<Item>

    init(_ source: Iter<Item>) {
        self.source = source
    }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override public func drop() throws(Panic) {
        try source.drop()
    }

    override public func next() throws(Panic) -> Item? { try source.nextBack() }
    override public func nextBack() throws(Panic) -> Item? { try source.next() }
    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
    override public var trustedLen: Swift.Bool { source.trustedLen }
    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBackBy(count) }
    override public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBy(count) }
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nthBack(index) }
    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, folder)
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, folder)
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, folder)
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, folder)
    }
}

/// `fuse`: the iterator until it ends, let go of then, and nothing after.
public final class FuseIter<Item>: Iter<Item> {
    var source: Iter<Item>?
    /// What its type is, whatever it holds now.
    let trusted: Swift.Bool
    let reading: Access
    let effects: Swift.Bool
    /// Whether it fuses a `FusedIterator`, which Rust's keeps and asks again once it ends.
    let keeps: Swift.Bool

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
    override public func drop() throws(Panic) {
        try source?.drop()
    }

    override public func next() throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in try running.next() }
    }

    override public func nextBack() throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in try running.nextBack() }
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in try running.nth(index) }
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in try running.nthBack(index) }
    }

    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard let running = source else { return count }
        let left = try running.advanceBy(count)
        if left != 0 { try clear(running) }
        return left
    }

    override public func sizeHint() throws(Panic) -> SizeHint { try source?.sizeHint() ?? (0, 0) }
    override public func len() throws(Panic) -> Swift.UInt { try source?.len() ?? 0 }
    override public var trustedLen: Swift.Bool { trusted }
    override public var access: Access { reading }
    override public var sideEffects: Swift.Bool { effects }

    override public func item(at index: Swift.UInt) throws(Panic) -> Item {
        guard let running = source else { fatalError("an item read by position of an ended fuse") }
        return try running.item(at: index)
    }

    override public func count() throws(Panic) -> Swift.UInt {
        try source?.count(at: StdLocations.current.iterators.fuseCountSource) ?? 0
    }
    override public func last() throws(Panic) -> Item? {
        try source?.last(at: StdLocations.current.iterators.fuseLastSource)
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let running = source else { return initial }
        return try running.fold(initial, folder)
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let running = source else { return initial }
        return try running.rfold(initial, folder)
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let running = source else { return .proceed(initial) }
        let flow = try running.tryFold(initial, folder)
        if case .proceed = flow { try clear(running) }
        return flow
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let running = source else { return .proceed(initial) }
        let flow = try running.tryRfold(initial, folder)
        if case .proceed = flow { try clear(running) }
        return flow
    }
}

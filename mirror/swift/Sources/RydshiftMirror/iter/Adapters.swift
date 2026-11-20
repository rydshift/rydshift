// The adapters of `Iterator` over one iterator, each stepping it through the methods Rust's
// steps it through.

public final class MapIter<Source, Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Source>
    var mapper: (Source) throws(Panic) -> Item
    var trackedMapper: ((Source, Location) throws(Panic) -> Item)?
    var remaking: Owning<Source, Item>?
    /// Whether it is the map a `Cloned` steps by, which calls the source at `Cloned`'s sites.
    let cloning: Swift.Bool

    init(_ source: Iter<Source>, _ mapper: @escaping (Source) throws(Panic) -> Item) {
        self.source = source
        self.mapper = mapper
        trackedMapper = nil
        remaking = nil
        cloning = false
    }

    /// The map a `Cloned` steps by, whose clone each item is.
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
        cloning = true
    }

    init(_ source: Iter<Source>, _ remaking: Owning<Source, Item>) {
        self.source = source
        mapper = { (value: Source) throws(Panic) in try remaking.call(value) }
        trackedMapper = nil
        self.remaking = remaking
        cloning = false
    }

    /// Where it calls the source's `next` and the rest: `Map`'s sites, or `Cloned`'s, whose folds
    /// are a map's.
    var nextSite: Location { cloning ? StdLocations.current.iterators.clonedNextNext : StdLocations.current.iterators.mapNextNext }
    var nextBackSite: Location { cloning ? StdLocations.current.iterators.clonedNextBackNextBack : StdLocations.current.iterators.mapNextBackNextBack }
    var sizeHintSite: Location { cloning ? StdLocations.current.iterators.clonedSizeHintSizeHint : StdLocations.current.iterators.mapSizeHintSizeHint }
    var lenSite: Location { cloning ? StdLocations.current.iterators.clonedLenLen : StdLocations.current.iterators.mapLenLen }
    var isEmptySite: Location { cloning ? StdLocations.current.iterators.clonedIsEmptyIsEmpty : StdLocations.current.iterators.mapIsEmptyIsEmpty }
    var tryFoldSite: Location { cloning ? StdLocations.current.iterators.clonedTryFoldTryFold : StdLocations.current.iterators.mapTryFoldTryFold }
    var tryRfoldSite: Location { cloning ? StdLocations.current.iterators.clonedTryRfoldTryRfold : StdLocations.current.iterators.mapTryRfoldTryRfold }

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
        guard let value = try source.next(at: nextSite) else { return nil }
        return try mapped(value, at: StdLocations.current.iterators.clonedOptionClone)
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        guard let value = try source.nextBack(at: nextBackSite) else { return nil }
        return try mapped(value, at: StdLocations.current.iterators.clonedOptionClone)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint(at: sizeHintSite) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len(at: lenSite) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source.isEmpty(at: isEmptySite) }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override var accessImpl: Access { source.access }
    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        try mapped(
            try source.item(at: index), at: StdLocations.current.iterators.clonedItemClone)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, at: StdLocations.current.iterators.mapFoldFold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedFoldClone))
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, at: StdLocations.current.iterators.mapRfoldRfold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedRfoldClone))
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, at: tryFoldSite) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: StdLocations.current.iterators.clonedTryFoldClone))
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, at: tryRfoldSite) { (accumulated: Accumulated, value: Source) throws(Panic) in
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

    /// As Rust's: the source's `find` and `rfind`.
    override func nextImpl() throws(Panic) -> Item? { try source.find(predicate, at: StdLocations.current.iterators.filterNextFind) }
    override func nextBackImpl() throws(Panic) -> Item? { try source.rfind(predicate, at: StdLocations.current.iterators.filterNextBackRfind) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint(at: StdLocations.current.iterators.filterSizeHintSizeHint).1) }

    /// As Rust's: a sum of whether each item passes, which overflows where a sum of `usize` does,
    /// after it reads the source's bound.
    override func countImpl() throws(Panic) -> Swift.UInt {
        _ = try source.sizeHint(at: StdLocations.current.iterators.filterCountSizeHint)
        return try source.fold(0, at: StdLocations.current.iterators.mapFoldFold) { (counted: Swift.UInt, item: Item) throws(Panic) in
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
        try source.fold(initial, at: StdLocations.current.iterators.filterFoldFold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : accumulated
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, at: StdLocations.current.iterators.filterRfoldRfold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : accumulated
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, at: StdLocations.current.iterators.filterTryFoldTryFold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : .proceed(accumulated)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, at: StdLocations.current.iterators.filterTryRfoldTryRfold) { (accumulated: Accumulated, item: Item) throws(Panic) in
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

    /// As Rust's: the source's `find_map`.
    override func nextImpl() throws(Panic) -> Item? { try source.findMap(mapper, at: StdLocations.current.iterators.filterMapNextFindMap) }

    override func nextBackImpl() throws(Panic) -> Item? {
        let found: Flow<Void, Item> = try source.tryRfold((), at: StdLocations.current.iterators.filterMapNextBackTryRfold) { (_: Void, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .proceed(()) }
            return .stop(mapped)
        }
        guard case .stop(let mapped) = found else { return nil }
        return mapped
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint(at: StdLocations.current.iterators.filterMapSizeHintSizeHint).1) }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, at: StdLocations.current.iterators.filterMapFoldFold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return accumulated }
            return try folder(accumulated, mapped)
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, at: StdLocations.current.iterators.filterMapRfoldRfold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return accumulated }
            return try folder(accumulated, mapped)
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, at: StdLocations.current.iterators.filterMapTryFoldTryFold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .proceed(accumulated) }
            return try folder(accumulated, mapped)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, at: StdLocations.current.iterators.filterMapTryRfoldTryRfold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return .proceed(accumulated) }
            return try folder(accumulated, mapped)
        }
    }
}

/// Whose sites a `map_while` calls its source at: its own, or those of the `scan` it stands for.
enum MappedWhile {
    case mapWhile
    case scan
}

/// `map_while`, and what `scan` steps, through a closure handed its state.
public final class MapWhileIter<Source, Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    let source: Iter<Source>
    let mapper: (Source) throws(Panic) -> Item?
    let remaking: Owning<Source, Item?>?
    /// Whose calls of the source it makes: `map_while`'s, or those of the `scan` it steps.
    let calling: MappedWhile

    init(_ source: Iter<Source>, calling: MappedWhile = .mapWhile, _ mapper: @escaping (Source) throws(Panic) -> Item?) {
        self.source = source
        self.mapper = mapper
        remaking = nil
        self.calling = calling
    }

    init(_ source: Iter<Source>, calling: MappedWhile = .mapWhile, _ remaking: Owning<Source, Item?>) {
        self.source = source
        mapper = { (value: Source) throws(Panic) in try remaking.call(value) }
        self.remaking = remaking
        self.calling = calling
    }

    /// Where it calls the source's `next`, `size_hint` and `try_fold`.
    var nextSite: Location { calling == .scan ? StdLocations.current.iterators.scanNextNext : StdLocations.current.iterators.mapWhileNextNext }
    var sizeHintSite: Location { calling == .scan ? StdLocations.current.iterators.scanSizeHintSizeHint : StdLocations.current.iterators.mapWhileSizeHintSizeHint }
    var tryFoldSite: Location { calling == .scan ? StdLocations.current.iterators.scanTryFoldTryFold : StdLocations.current.iterators.mapWhileTryFoldTryFold }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let value = try source.next(at: nextSite) else { return nil }
        return try mapper(value)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint(at: sizeHintSite).1) }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryFold(initial, at: tryFoldSite) {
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

    override func nextImpl() throws(Panic) -> Item? { try source.nextBack(at: StdLocations.current.iterators.revNextNextBack) }
    override func nextBackImpl() throws(Panic) -> Item? { try source.next(at: StdLocations.current.iterators.revNextBackNext) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint(at: StdLocations.current.iterators.revSizeHintSizeHint) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len(at: StdLocations.current.iterators.revLenLen) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source.isEmpty(at: StdLocations.current.iterators.revIsEmptyIsEmpty) }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count, at: StdLocations.current.iterators.revAdvanceByAdvanceBackBy)
    }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBy(count, at: StdLocations.current.iterators.revAdvanceBackByAdvanceBy)
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nthBack(index, at: StdLocations.current.iterators.revNthNthBack) }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index, at: StdLocations.current.iterators.revNthBackNth) }

    /// As Rust's: `find` is the source's `rfind`, which Rust's `Rev` overrides its own with, and
    /// `rfind` the source's `find`.
    override func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item?? {
        .some(try source.rfind(predicate, at: StdLocations.current.iterators.revFindRfind))
    }
    override func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        try ownFindImpl(predicate)
    }
    override func ownRfindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        .some(try source.find(predicate, at: StdLocations.current.iterators.revRfindFind))
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, at: StdLocations.current.iterators.revFoldRfold, folder)
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, at: StdLocations.current.iterators.revRfoldFold, folder)
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, at: StdLocations.current.iterators.revTryFoldTryRfold, folder)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, at: StdLocations.current.iterators.revTryRfoldTryFold, folder)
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

    /// Of Rust's two impls, the one for a source Rust knows to be fused, or the other.
    private func site(_ fused: Location, _ other: Location) -> Location {
        keeps ? fused : other
    }

    override func nextImpl() throws(Panic) -> Item? {
        // The other impl hands `Iterator::next` to `and_then_or_clear`, which calls it through its shim.
        try stepped { (running: Iter<Item>) throws(Panic) in
            try running.next(at: site(StdLocations.current.iterators.fusedImplNextNext, StdLocations.current.iterators.fnShimNext))
        }
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in
            try running.nextBack(at: site(StdLocations.current.iterators.fusedImplNextBackNextBack, StdLocations.current.iterators.fuseImplNextBackNextBack))
        }
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in
            try running.nth(index, at: site(StdLocations.current.iterators.fusedImplNthNth, StdLocations.current.iterators.fuseImplNthNth))
        }
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped { (running: Iter<Item>) throws(Panic) in
            try running.nthBack(index, at: site(StdLocations.current.iterators.fusedImplNthBackNthBack, StdLocations.current.iterators.fuseImplNthBackNthBack))
        }
    }

    /// As Rust's: the source's `find` and `rfind`, which Rust's `Fuse` overrides its own with.
    override func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item?? {
        .some(try stepped { (running: Iter<Item>) throws(Panic) in
            try running.find(predicate, at: site(StdLocations.current.iterators.fusedImplFindFind, StdLocations.current.iterators.fuseImplFindFind))
        })
    }
    override func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        try ownFindImpl(predicate)
    }
    override func ownRfindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        .some(try stepped { (running: Iter<Item>) throws(Panic) in
            try running.rfind(predicate, at: site(StdLocations.current.iterators.fusedImplRfindRfind, StdLocations.current.iterators.fuseImplRfindRfind))
        })
    }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard let running = source else { return count }
        let left = try running.advanceBy(count, at: site(StdLocations.current.iterators.fusedImplAdvanceByAdvanceBy, StdLocations.current.iterators.fuseImplAdvanceByAdvanceBy))
        if left != 0 { try clear(running) }
        return left
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source?.sizeHint(at: StdLocations.current.iterators.fuseSizeHintSizeHint) ?? (0, 0) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source?.len(at: StdLocations.current.iterators.fuseLenLen) ?? 0 }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source?.isEmpty(at: StdLocations.current.iterators.fuseIsEmptyIsEmpty) ?? true }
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
        return try running.fold(initial, at: StdLocations.current.iterators.fuseFoldFold, folder)
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let running = source else { return initial }
        return try running.rfold(initial, at: StdLocations.current.iterators.fuseRfoldRfold, folder)
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let running = source else { return .proceed(initial) }
        let flow = try running.tryFold(initial, at: site(StdLocations.current.iterators.fusedImplTryFoldTryFold, StdLocations.current.iterators.fuseImplTryFoldTryFold), folder)
        if case .proceed = flow { try clear(running) }
        return flow
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let running = source else { return .proceed(initial) }
        let flow = try running.tryRfold(initial, at: site(StdLocations.current.iterators.fusedImplTryRfoldTryRfold, StdLocations.current.iterators.fuseImplTryRfoldTryRfold), folder)
        if case .proceed = flow { try clear(running) }
        return flow
    }
}

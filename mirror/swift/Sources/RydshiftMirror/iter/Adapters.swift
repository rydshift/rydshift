// The adapters of `Iterator` over one iterator, each stepping it through the methods Rust's
// steps it through.

public final class MapIter<Source, Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Source>
    var mapper: (Source) throws(Panic) -> Item
    var trackedMapper: ((Source, Location) throws(Panic) -> Item)?
    var remaking: Owning<Source, Item>?
    /// A function it calls that takes where it is called and the line of the `Fn` trait's method.
    var located: Owning<Source, Location, Location, Item>?
    /// Whether it is the map a `Cloned` steps by, which calls the source at `Cloned`'s sites.
    let cloning: Swift.Bool

    init(_ source: Iter<Source>, _ mapper: @escaping (Source) throws(Panic) -> Item) {
        self.source = source
        self.mapper = mapper
        trackedMapper = nil
        remaking = nil
        located = nil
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
        located = nil
        cloning = true
    }

    /// The map by a function that takes where it is called.
    init(_ source: Iter<Source>, located: Owning<Source, Location, Location, Item>) {
        self.source = source
        mapper = { (value: Source) throws(Panic) in
            try located.call(
                value, StdLocations.current.iterators.mapClosureCall, StdLocations.current.library.fnMutCallMut)
        }
        trackedMapper = { (value: Source, location: Location) throws(Panic) in
            try located.call(value, location, StdLocations.current.library.fnMutCallMut)
        }
        remaking = nil
        self.located = located
        cloning = false
    }

    init(_ source: Iter<Source>, _ remaking: Owning<Source, Item>) {
        self.source = source
        mapper = { (value: Source) throws(Panic) in try remaking.call(value) }
        trackedMapper = nil
        self.remaking = remaking
        located = nil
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

    /// Where it calls its function on an item: as `Map` calls it, or as `Cloned` calls `clone`.
    var optionSite: Location { cloning ? StdLocations.current.iterators.clonedOptionClone : StdLocations.current.iterators.mapClosureCall }
    var itemSite: Location { cloning ? StdLocations.current.iterators.clonedItemClone : StdLocations.current.iterators.mapItemClosureCall }
    var foldCallSite: Location { cloning ? StdLocations.current.iterators.clonedFoldClone : StdLocations.current.iterators.mapFoldClosureCall }
    var rfoldCallSite: Location { cloning ? StdLocations.current.iterators.clonedRfoldClone : StdLocations.current.iterators.mapFoldClosureCall }
    var tryFoldCallSite: Location { cloning ? StdLocations.current.iterators.clonedTryFoldClone : StdLocations.current.iterators.mapTryFoldClosureCall }

    func mapped(_ value: Source, at location: Location) throws(Panic) -> Item {
        if let trackedMapper { return try trackedMapper(value, location) }
        return try mapper(value)
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else if let located { try located.drop() }
            try dropClosure()
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let value = try source.next(at: nextSite) else { return nil }
        return try mapped(value, at: optionSite)
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        guard let value = try source.nextBack(at: nextBackSite) else { return nil }
        return try mapped(value, at: optionSite)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint(at: sizeHintSite) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len(at: lenSite) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source.isEmpty(at: isEmptySite) }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override var accessImpl: Access { source.access }
    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        try mapped(
            try source.item(at: index), at: itemSite)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.fold(initial, at: StdLocations.current.iterators.mapFoldFold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: foldCallSite))
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try source.rfold(initial, at: StdLocations.current.iterators.mapRfoldRfold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: rfoldCallSite))
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, at: tryFoldSite) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: tryFoldCallSite))
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, at: tryRfoldSite) { (accumulated: Accumulated, value: Source) throws(Panic) in
            try folder(accumulated, try mapped(
                value, at: tryFoldCallSite))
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
    /// A predicate that tracks its caller, handed where each method calls it.
    var located: ((Item, Location, Location) throws(Panic) -> Swift.Bool)? = nil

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

    convenience init(_ source: Iter<Item>, located: @escaping (Item, Location, Location) throws(Panic) -> Swift.Bool) {
        self.init(source, unsited(located))
        self.located = located
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    /// As Rust's: the source's `find` and `rfind`.
    override func nextImpl() throws(Panic) -> Item? { try source.find(sited(predicate, located, at: StdLocations.current.iterators.filterNextCalled), at: StdLocations.current.iterators.filterNextFind) }
    override func nextBackImpl() throws(Panic) -> Item? { try source.rfind(sited(predicate, located, at: StdLocations.current.iterators.filterNextBackCalled), at: StdLocations.current.iterators.filterNextBackRfind) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint(at: StdLocations.current.iterators.filterSizeHintSizeHint).1) }

    /// As Rust's: a sum of whether each item passes, which overflows where a sum of `usize` does,
    /// after it reads the source's bound.
    override func countImpl() throws(Panic) -> Swift.UInt {
        let predicate = sited(self.predicate, located, at: StdLocations.current.iterators.filterCountCalled)
        _ = try source.sizeHint(at: StdLocations.current.iterators.filterCountSizeHint)
        if dropItem == nil {
            return try source.fold(0, at: StdLocations.current.iterators.mapFoldFold) { (counted: Swift.UInt, item: Item) throws(Panic) in
                try Integer<Swift.UInt>.add(
                    counted, try predicate(item) ? 1 : 0,
                    at: StdLocations.current.iterators.integerSumUsizeOverflow)
            }
        }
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
        let predicate = sited(self.predicate, located, at: StdLocations.current.iterators.filterFoldCalled)
        if dropItem == nil {
            return try source.fold(initial, at: StdLocations.current.iterators.filterFoldFold) { (accumulated: Accumulated, item: Item) throws(Panic) in
                try predicate(item) ? try folder(accumulated, item) : accumulated
            }
        }
        return try source.fold(initial, at: StdLocations.current.iterators.filterFoldFold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : accumulated
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        let predicate = sited(self.predicate, located, at: StdLocations.current.iterators.filterRfoldCalled)
        if dropItem == nil {
            return try source.rfold(initial, at: StdLocations.current.iterators.filterRfoldRfold) { (accumulated: Accumulated, item: Item) throws(Panic) in
                try predicate(item) ? try folder(accumulated, item) : accumulated
            }
        }
        return try source.rfold(initial, at: StdLocations.current.iterators.filterRfoldRfold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : accumulated
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let predicate = sited(self.predicate, located, at: StdLocations.current.iterators.filterTryFoldCalled)
        if dropItem == nil {
            return try source.tryFold(initial, at: StdLocations.current.iterators.filterTryFoldTryFold) { (accumulated: Accumulated, item: Item) throws(Panic) in
                try predicate(item) ? try folder(accumulated, item) : .proceed(accumulated)
            }
        }
        return try source.tryFold(initial, at: StdLocations.current.iterators.filterTryFoldTryFold) { (accumulated: Accumulated, item: Item) throws(Panic) in
            try kept(item, predicate) ? try folder(accumulated, item) : .proceed(accumulated)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let predicate = sited(self.predicate, located, at: StdLocations.current.iterators.filterTryRfoldCalled)
        if dropItem == nil {
            return try source.tryRfold(initial, at: StdLocations.current.iterators.filterTryRfoldTryRfold) { (accumulated: Accumulated, item: Item) throws(Panic) in
                try predicate(item) ? try folder(accumulated, item) : .proceed(accumulated)
            }
        }
        return try source.tryRfold(initial, at: StdLocations.current.iterators.filterTryRfoldTryRfold) { (accumulated: Accumulated, item: Item) throws(Panic) in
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
    /// A closure that tracks its caller, handed where each method calls it.
    var located: ((Source, Location, Location) throws(Panic) -> Item?)? = nil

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

    convenience init(_ source: Iter<Source>, located: @escaping (Source, Location, Location) throws(Panic) -> Item?) {
        self.init(source, unsited(located))
        self.located = located
    }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    /// As Rust's: the source's `find_map`.
    override func nextImpl() throws(Panic) -> Item? { try source.findMap(sited(mapper, located, at: StdLocations.current.iterators.filterMapNextCalled), at: StdLocations.current.iterators.filterMapNextFindMap) }

    override func nextBackImpl() throws(Panic) -> Item? {
        let mapper = sited(self.mapper, located, at: StdLocations.current.iterators.filterMapNextBackCalled)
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
        let mapper = sited(self.mapper, located, at: StdLocations.current.iterators.filterMapFoldCalled)
        return try source.fold(initial, at: StdLocations.current.iterators.filterMapFoldFold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return accumulated }
            return try folder(accumulated, mapped)
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        let mapper = sited(self.mapper, located, at: StdLocations.current.iterators.filterMapRfoldCalled)
        return try source.rfold(initial, at: StdLocations.current.iterators.filterMapRfoldRfold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            guard let mapped = try mapper(value) else { return accumulated }
            return try folder(accumulated, mapped)
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let mapper = sited(self.mapper, located, at: StdLocations.current.iterators.filterMapTryFoldCalled)
        return try source.tryFold(initial, at: StdLocations.current.iterators.filterMapTryFoldTryFold) { (accumulated: Accumulated, value: Source) throws(Panic) in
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

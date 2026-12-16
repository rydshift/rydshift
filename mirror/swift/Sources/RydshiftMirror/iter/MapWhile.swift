// `map_while`, and the `scan` it steps.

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
    /// A closure that tracks its caller, handed where each method calls it.
    var located: ((Source, Location, Location) throws(Panic) -> Item?)? = nil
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

    convenience init(
        _ source: Iter<Source>, calling: MappedWhile = .mapWhile,
        located: @escaping (Source, Location, Location) throws(Panic) -> Item?
    ) {
        self.init(source, calling: calling, unsited(located))
        self.located = located
    }

    /// Where it calls the source's `next`, `size_hint` and `try_fold`.
    var nextSite: Location { calling == .scan ? StdLocations.current.iterators.scanNextNext : StdLocations.current.iterators.mapWhileNextNext }
    var sizeHintSite: Location { calling == .scan ? StdLocations.current.iterators.scanSizeHintSizeHint : StdLocations.current.iterators.mapWhileSizeHintSizeHint }
    /// Where it calls its closure, in `next` and in `try_fold`.
    var nextCallSite: Location { calling == .scan ? StdLocations.current.iterators.scanNextCalled : StdLocations.current.iterators.mapWhileNextCalled }
    var tryFoldCallSite: Location { calling == .scan ? StdLocations.current.iterators.scanTryFoldCalled : StdLocations.current.iterators.mapWhileTryFoldCalled }
    var tryFoldSite: Location { calling == .scan ? StdLocations.current.iterators.scanTryFoldTryFold : StdLocations.current.iterators.mapWhileTryFoldTryFold }

    /// The drop: what it adapts, then the closure it calls, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        let mapper = sited(self.mapper, located, at: nextCallSite)
        guard let value = try source.next(at: nextSite) else { return nil }
        return try mapper(value)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, try source.sizeHint(at: sizeHintSite).1) }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let mapper = sited(self.mapper, located, at: tryFoldCallSite)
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

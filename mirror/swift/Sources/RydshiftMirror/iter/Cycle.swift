/// `cycle`: what it runs, and once that ends, a clone of the original, made as the iterator was
/// when the cycle was made, as Rust's `Cycle` holds `orig` and `iter`. It is empty where the
/// original is, and endless otherwise.
public final class CycleIter<Item>: Iter<Item> {
    let original: Iter<Item>
    var running: Iter<Item>
    /// `Clone` of the iterator's type.
    let cloning: (Iter<Item>, Location) throws(Panic) -> Iter<Item>

    init(
        _ original: Iter<Item>, _ running: Iter<Item>,
        _ cloning: @escaping (Iter<Item>, Location) throws(Panic) -> Iter<Item>
    ) {
        self.original = original
        self.running = running
        self.cloning = cloning
    }

    /// `self.iter = self.orig.clone()`: the clone is made, then the one it ran is dropped, which
    /// leaves the clone in its place as a panic of that drop unwinds.
    private func restart(at location: Location) throws(Panic) {
        let ended = running
        running = try cloning(original, location)
        try ended.drop()
    }

    /// The drop: the original, then what it runs, as Rust's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try original.drop() }) { () throws(Panic) in
            try running.drop()
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        if let item = try running.next(at: StdLocations.current.iterators.cycleNextNextIter1) { return item }
        try restart(at: StdLocations.current.iterators.cycleNextClone)
        return try running.next(at: StdLocations.current.iterators.cycleNextNextIter2)
    }

    /// Empty where the original is, endless where it has an item, and either where it may.
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        switch try original.sizeHint() {
        case (0, .some(0)): return (0, 0)
        case (0, _): return (0, nil)
        default: return (Swift.UInt.max, nil)
        }
    }

    /// Rust's: what it runs to its end, then a whole round, which says whether the original is
    /// empty, and round after round only where it is not.
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated: Accumulated
        switch try running.tryFold(initial, at: StdLocations.current.iterators.cycleTryFoldTryFoldIter1, folder) {
        case .proceed(let folded): accumulated = folded
        case .stop(let stop): return .stop(stop)
        }
        try restart(at: StdLocations.current.iterators.cycleTryFoldClone)
        var empty = true
        let round = try running.tryFold(accumulated, at: StdLocations.current.iterators.cycleTryFoldTryFoldIter2) { (held: Accumulated, item: Item) throws(Panic) in
            empty = false
            return try folder(held, item)
        }
        switch round {
        case .proceed(let folded): accumulated = folded
        case .stop(let stop): return .stop(stop)
        }
        if empty { return .proceed(accumulated) }
        while true {
            try restart(at: StdLocations.current.iterators.cycleTryFoldClone)
            switch try running.tryFold(accumulated, at: StdLocations.current.iterators.cycleTryFoldTryFoldIter3, folder) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
    }

    /// Rust's: what it runs, then round after round, until a round takes nothing of what is left.
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        var left = try running.advanceBy(count, at: StdLocations.current.iterators.cycleAdvanceByAdvanceByIter1)
        if left == 0 { return 0 }
        while left > 0 {
            try restart(at: StdLocations.current.iterators.cycleAdvanceByClone)
            let rest = try running.advanceBy(left, at: StdLocations.current.iterators.cycleAdvanceByAdvanceByIter2)
            if rest == 0 || rest == left { return rest }
            left = rest
        }
        return left
    }

    /// `Cycle<I>` derives `Clone`: a clone of the original, then of what it runs.
    public enum Clone<SourceClone: CloneWitness>: CloneWitness where SourceClone.Value == Iter<Item> {
        public typealias Value = CycleIter<Item>

        public static func clone(_ value: CycleIter<Item>, at location: Location) throws(Panic) -> CycleIter<Item> {
            let original = try SourceClone.clone(
                value.original, at: StdLocations.current.iterators.cycleClone)
            let running = try original.whileHeld { () throws(Panic) in
                try SourceClone.clone(value.running, at: StdLocations.current.iterators.cycleCloneIter)
            }
            return CycleIter(original, running, value.cloning).dropsAs(value)
        }
    }
}

extension Iter {
    /// `cycle`, cloning the iterator by `Cloning`: the iterator, which it drops where its clone
    /// panics, runs first, and the clone is the original.
    public func cycle<Cloning: CloneWitness>(_ cloning: Cloning.Type) throws(Panic) -> CycleIter<Item>
    where Cloning.Value == Iter<Item> {
        let original = try whileHeld { () throws(Panic) in
            try Cloning.clone(self, at: StdLocations.current.iterators.cycleNewClone)
        }
        return CycleIter(original, self) {
            (iterator: Iter<Item>, location: Location) throws(Panic) in
            try Cloning.clone(iterator, at: location)
        }
    }
}

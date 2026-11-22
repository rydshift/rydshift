/// `step_by`: the first item, then each `step`th after it, each reached through the source's
/// `nth`.
public final class StepByIter<Item>: Iter<Item> {
    var source: Iter<Item>
    var stepMinusOne: Swift.UInt
    var firstTake = true

    /// A step of zero panics, dropping the source, a parameter of Rust's `StepBy::new`.
    init(_ source: Iter<Item>, _ step: Swift.UInt) throws(Panic) {
        guard step != 0 else {
            try source.owning {
                () throws(Panic) in
                try Panics.raise("assertion failed: step != 0", at: StdLocations.current.iterators.stepByZero)
            }
        }
        self.source = source
        stepMinusOne = step - 1
    }

    /// A clone's, or a crossing's: what `source` is made of `original`'s, as far through its steps.
    init<Original>(_ source: Iter<Item>, as original: StepByIter<Original>) {
        self.source = source
        stepMinusOne = original.stepMinusOne
        firstTake = original.firstTake
    }

    var step: Swift.UInt { stepMinusOne + 1 }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try source.drop()
    }

    override func nextImpl() throws(Panic) -> Item? {
        let skipped = firstTake ? 0 : stepMinusOne
        firstTake = false
        return try source.nth(skipped, at: StdLocations.current.iterators.stepByImplNextNth)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let counted = { (length: Swift.UInt) -> Swift.UInt in
            self.firstTake ? (length == 0 ? 0 : 1 + (length - 1) / self.step) : length / self.step
        }
        let (lower, upper) = try source.sizeHint(at: StdLocations.current.iterators.stepByImplSizeHintSizeHint)
        return (counted(lower), upper.map(counted))
    }

    override var trustedLenImpl: Swift.Bool { source.access == .coercible }

    /// As Rust's: the first item, then one `nth` of the source as far as a `usize` reaches.
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        var wanted = index
        if firstTake {
            firstTake = false
            guard let first = try source.next(at: StdLocations.current.iterators.stepByImplNthNext) else { return nil }
            if wanted == 0 { return first }
            wanted -= 1
        }
        var stride = step
        if wanted == Swift.UInt.max {
            guard try source.passed(try source.nth(stride - 1, at: StdLocations.current.iterators.stepByImplNthNthIter2)) else { return nil }
        } else {
            wanted += 1
        }
        while true {
            let (product, overflow) = wanted.multipliedReportingOverflow(by: stride)
            if !overflow { return try source.nth(product - 1, at: StdLocations.current.iterators.stepByImplNthNthIter1) }
            let reachN = Swift.UInt.max / wanted
            let reachStep = Swift.UInt.max / stride
            let byN = reachN * wanted
            let byStep = reachStep * stride
            let reached: Swift.UInt
            if byN > byStep {
                stride -= reachN
                reached = byN
            } else {
                wanted -= reachStep
                reached = byStep
            }
            guard try source.passed(try source.nth(reached - 1, at: StdLocations.current.iterators.stepByImplNthNthIter3)) else { return nil }
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        if firstTake {
            firstTake = false
            guard let first = try source.next(at: StdLocations.current.iterators.stepByImplTryFoldNext) else { return .proceed(accumulated) }
            switch try folder(accumulated, first) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        let skipped = stepMinusOne
        return try FromFn { () throws(Panic) in try self.source.nth(skipped, at: StdLocations.current.iterators.stepByImplTryFoldNth) }.tryFold(accumulated, folder)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        if firstTake {
            firstTake = false
            guard let first = try source.next(at: StdLocations.current.iterators.stepByImplFoldNext) else { return accumulated }
            accumulated = try folder(accumulated, first)
        }
        let skipped = stepMinusOne
        return try FromFn { () throws(Panic) in try self.source.nth(skipped, at: StdLocations.current.iterators.stepByImplFoldNth) }.fold(accumulated, folder)
    }

    /// Where the source's last item it gives is, from the back.
    private func backIndex() throws(Panic) -> Swift.UInt {
        let remainder = try source.len(at: StdLocations.current.iterators.stepByNextBackIndexLen) % step
        if firstTake { return remainder == 0 ? stepMinusOne : remainder - 1 }
        return remainder
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        try source.nthBack(try backIndex(), at: StdLocations.current.iterators.stepByBackImplNextBackNthBack)
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        let (stretched, overflow) = index.multipliedReportingOverflow(by: step)
        let skipped = saturatingAdd(overflow ? Swift.UInt.max : stretched, try backIndex())
        return try source.nthBack(skipped, at: StdLocations.current.iterators.stepByBackImplNthBackNthBack)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard let last = try nextBack() else { return .proceed(initial) }
        switch try folder(initial, last) {
        case .proceed(let accumulated):
            let skipped = stepMinusOne
            return try FromFn { () throws(Panic) in try self.source.nthBack(skipped, at: StdLocations.current.iterators.stepByBackImplTryRfoldNthBack) }.tryFold(accumulated, folder)
        case .stop(let stop):
            return .stop(stop)
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard let last = try nextBack() else { return initial }
        let accumulated = try folder(initial, last)
        let skipped = stepMinusOne
        return try FromFn { () throws(Panic) in try self.source.nthBack(skipped, at: StdLocations.current.iterators.stepByBackImplRfoldNthBack) }.fold(accumulated, folder)
    }
}

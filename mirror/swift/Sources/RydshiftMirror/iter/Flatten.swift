/// How many items each item a flattening flattens holds, as Rust's `FlattenCompat` tells from its
/// type: any number; as many as an array's length (`ConstSizeIntoIterator`); or at most one
/// (`OneShot`: an option or a result, or an array of no item or one), which it reads without
/// holding the inner iterator.
public enum Holds {
    case many
    case fixed(Swift.UInt)
    case atMostOne(fixed: Swift.UInt?)
}

/// `flatten`, and `flat_map`, which is `flatten` of the closure mapped over the source: a fused
/// source, each of its items made an iterator by `into`, and the inner iterators at the front
/// and the back, each let go of once it ends.
public final class FlattenIter<Source, Item>: Iter<Item> {
    let source: FuseIter<Source>
    let into: (Source) throws(Panic) -> Iter<Item>
    let holds: Holds
    var front: Iter<Item>?
    var back: Iter<Item>?

    init(
        _ source: Iter<Source>, _ into: @escaping (Source) throws(Panic) -> Iter<Item>, _ holds: Holds,
        keeps: Swift.Bool
    ) {
        self.source = FuseIter(source, keeps: keeps)
        self.into = into
        self.holds = holds
    }

    /// A clone's: `source` and the inner iterators, each made and read as by `original`.
    init(_ source: FuseIter<Source>, _ front: Iter<Item>?, _ back: Iter<Item>?, as original: FlattenIter<Source, Item>) {
        self.source = source
        into = original.into
        holds = original.holds
        self.front = front
        self.back = back
    }

    var oneShot: Swift.Bool {
        if case .atMostOne = holds { return true }
        return false
    }

    /// The only item an item of the source holds, where it holds one.
    private func only(_ item: Source) throws(Panic) -> Item? {
        try into(item).next()
    }

    /// `and_then_or_clear` of the inner iterator in `slot`.
    private func inner(_ slot: End, _ step: (Iter<Item>) throws(Panic) -> Item?) throws(Panic) -> Item? {
        let held = slot == .front ? front : back
        guard let iterator = held else { return nil }
        if let value = try step(iterator) { return value }
        try clear(slot)
        return nil
    }

    /// `None` written to `slot`, which drops the inner iterator it held.
    private func clear(_ slot: End) throws(Panic) {
        let held = slot == .front ? front : back
        if slot == .front { front = nil } else { back = nil }
        try held?.drop()
    }

    /// `Option::insert` of `iterator` into `slot`, which drops the inner iterator it held.
    private func insert(_ slot: End, _ iterator: Iter<Item>) throws(Panic) -> Iter<Item> {
        let held = slot == .front ? front : back
        if slot == .front { front = iterator } else { back = iterator }
        try held?.drop()
        return iterator
    }

    /// What `step` gives of `iterator`, which it consumes: dropped once `step` ends, and as it
    /// panics.
    private func consumed<Accumulated>(
        _ iterator: Iter<Item>, _ step: (Iter<Item>) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try Panics.withCleanup({ () throws(Panic) in try step(iterator) }) { () throws(Panic) in try iterator.drop() }
    }

    /// The drop: what it adapts and the closure it calls, then the inner iterators, as its Rust
    /// type's fields drop.
    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try dropAdapted(source) }) { () throws(Panic) in
            try Panics.withCleanup({ () throws(Panic) in try front?.drop() }) { () throws(Panic) in try back?.drop() }
        }
    }

    override func nextImpl() throws(Panic) -> Item? {
        if oneShot {
            while let item = try source.next() {
                if let value = try only(item) { return value }
            }
            return nil
        }
        // Rust steps each inner iterator from the front through `Iterator::next`'s shim.
        let forward = { (iterator: Iter<Item>) throws(Panic) -> Item? in try iterator.next(at: StdLocations.current.iterators.fnShimNext) }
        while true {
            if let value = try inner(.front, forward) { return value }
            guard let item = try source.next() else { return try inner(.back, forward) }
            front = try into(item)
        }
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        if oneShot {
            while let item = try source.nextBack() {
                if let value = try only(item) { return value }
            }
            return nil
        }
        let ofBack = { (iterator: Iter<Item>) throws(Panic) -> Item? in
            try iterator.nextBack(at: StdLocations.current.iterators.flattenCompatNextBackNextBackB1)
        }
        let ofFront = { (iterator: Iter<Item>) throws(Panic) -> Item? in
            try iterator.nextBack(at: StdLocations.current.iterators.flattenCompatNextBackNextBackF2)
        }
        while true {
            if let value = try inner(.back, ofBack) { return value }
            guard let item = try source.nextBack() else { return try inner(.front, ofFront) }
            back = try into(item)
        }
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let (sourceLower, sourceUpper) = try source.sizeHint()
        switch holds {
        case .atMostOne(fixed: 0): return (0, 0)
        case .atMostOne(fixed: 1): return (sourceLower, sourceUpper)
        case .atMostOne: return (0, sourceUpper)
        case .many, .fixed: break
        }
        // Rust reads each through `U::size_hint`, called by its shim.
        let (frontLower, frontUpper) = try front?.sizeHint(at: StdLocations.current.iterators.fnShimSizeHint) ?? (0, 0)
        let (backLower, backUpper) = try back?.sizeHint(at: StdLocations.current.iterators.fnShimSizeHint) ?? (0, 0)
        let lower = saturatingAdd(frontLower, backLower)
        if case .fixed(let size) = holds {
            let (spread, overflow) = sourceLower.multipliedReportingOverflow(by: size)
            var upper: Swift.UInt? = nil
            if let frontBound = frontUpper, let backBound = backUpper, let sourceBound = sourceUpper {
                let (held, beyond) = size.multipliedReportingOverflow(by: sourceBound)
                if !beyond, let inner = checkedAdd(frontBound, backBound) { upper = checkedAdd(inner, held) }
            }
            return (saturatingAdd(overflow ? Swift.UInt.max : spread, lower), upper)
        }
        if sourceLower == 0, sourceUpper == 0, let frontBound = frontUpper, let backBound = backUpper {
            return (lower, checkedAdd(frontBound, backBound))
        }
        return (lower, nil)
    }

    override var trustedLenImpl: Swift.Bool {
        switch holds {
        case .fixed, .atMostOne(fixed: _?): return source.trustedLen
        case .many, .atMostOne(fixed: nil): return false
        }
    }

    /// `iter_try_fold`: `step` of each inner iterator, from the front.
    private func innerTryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ step: (Accumulated, Iter<Item>) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        if let iterator = front {
            switch try step(accumulated, iterator) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        try clear(.front)
        let flow = try source.tryFold(accumulated) { (accumulated: Accumulated, item: Source) throws(Panic) in
            try step(accumulated, try insert(.front, try into(item)))
        }
        switch flow {
        case .proceed(let folded): accumulated = folded
        case .stop(let stop): return .stop(stop)
        }
        try clear(.front)
        if let iterator = back {
            switch try step(accumulated, iterator) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        try clear(.back)
        return .proceed(accumulated)
    }

    /// `iter_try_rfold`: `step` of each inner iterator, from the back.
    private func innerTryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ step: (Accumulated, Iter<Item>) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        if let iterator = back {
            switch try step(accumulated, iterator) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        try clear(.back)
        let flow = try source.tryRfold(accumulated) { (accumulated: Accumulated, item: Source) throws(Panic) in
            try step(accumulated, try insert(.back, try into(item)))
        }
        switch flow {
        case .proceed(let folded): accumulated = folded
        case .stop(let stop): return .stop(stop)
        }
        try clear(.back)
        if let iterator = front {
            switch try step(accumulated, iterator) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        try clear(.front)
        return .proceed(accumulated)
    }

    /// `iter_fold`: `step` of each inner iterator, the one at the front first, each consumed by
    /// it and let go of as it is taken.
    private func innerFold<Accumulated>(
        _ initial: Accumulated, _ step: (Accumulated, Iter<Item>) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        if let iterator = front {
            front = nil
            accumulated = try consumed(iterator) { (held: Iter<Item>) throws(Panic) in try step(accumulated, held) }
        }
        accumulated = try source.fold(accumulated) { (accumulated: Accumulated, item: Source) throws(Panic) in
            try consumed(try into(item)) { (held: Iter<Item>) throws(Panic) in try step(accumulated, held) }
        }
        if let iterator = back {
            back = nil
            accumulated = try consumed(iterator) { (held: Iter<Item>) throws(Panic) in try step(accumulated, held) }
        }
        return accumulated
    }

    private func innerRfold<Accumulated>(
        _ initial: Accumulated, _ step: (Accumulated, Iter<Item>) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        if let iterator = back {
            back = nil
            accumulated = try consumed(iterator) { (held: Iter<Item>) throws(Panic) in try step(accumulated, held) }
        }
        accumulated = try source.rfold(accumulated) { (accumulated: Accumulated, item: Source) throws(Panic) in
            try consumed(try into(item)) { (held: Iter<Item>) throws(Panic) in try step(accumulated, held) }
        }
        if let iterator = front {
            front = nil
            accumulated = try consumed(iterator) { (held: Iter<Item>) throws(Panic) in try step(accumulated, held) }
        }
        return accumulated
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        if oneShot {
            return try source.tryFold(initial) { (accumulated: Accumulated, item: Source) throws(Panic) in
                guard let value = try only(item) else { return .proceed(accumulated) }
                return try folder(accumulated, value)
            }
        }
        return try innerTryFold(initial) { (accumulated: Accumulated, iterator: Iter<Item>) throws(Panic) in
            try iterator.tryFold(accumulated, at: StdLocations.current.iterators.flattenCompatTryFoldTryFold, folder)
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        if oneShot {
            return try source.tryRfold(initial) { (accumulated: Accumulated, item: Source) throws(Panic) in
                guard let value = try only(item) else { return .proceed(accumulated) }
                return try folder(accumulated, value)
            }
        }
        return try innerTryRfold(initial) { (accumulated: Accumulated, iterator: Iter<Item>) throws(Panic) in
            try iterator.tryRfold(accumulated, at: StdLocations.current.iterators.flattenCompatTryRfoldTryRfold, folder)
        }
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if oneShot {
            return try source.fold(initial) { (accumulated: Accumulated, item: Source) throws(Panic) in
                guard let value = try only(item) else { return accumulated }
                return try folder(accumulated, value)
            }
        }
        return try innerFold(initial) { (accumulated: Accumulated, iterator: Iter<Item>) throws(Panic) in
            try iterator.fold(accumulated, at: StdLocations.current.iterators.flattenCompatFoldFold, folder)
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if oneShot {
            return try source.rfold(initial) { (accumulated: Accumulated, item: Source) throws(Panic) in
                guard let value = try only(item) else { return accumulated }
                return try folder(accumulated, value)
            }
        }
        return try innerRfold(initial) { (accumulated: Accumulated, iterator: Iter<Item>) throws(Panic) in
            try iterator.rfold(accumulated, at: StdLocations.current.iterators.flattenCompatRfoldRfold, folder)
        }
    }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if oneShot {
            guard count != 0 else { return try source.advanceBy(0) }
            let flow: Flow<Swift.UInt, Void> = try source.tryFold(count) { (left: Swift.UInt, item: Source) throws(Panic) in
                guard try only(item) != nil else { return .proceed(left) }
                return left == 1 ? .stop(()) : .proceed(left - 1)
            }
            guard case .proceed(let left) = flow else { return 0 }
            return left
        }
        let flow: Flow<Swift.UInt, Void> = try innerTryFold(count) { (left: Swift.UInt, iterator: Iter<Item>) throws(Panic) in
            let remaining = try iterator.advanceBy(left, at: StdLocations.current.iterators.flattenCompatAdvanceByAdvanceBy)
            return remaining == 0 ? .stop(()) : .proceed(remaining)
        }
        guard case .proceed(let left) = flow else { return 0 }
        return left
    }

    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if oneShot {
            guard count != 0 else { return try source.advanceBackBy(0) }
            let flow: Flow<Swift.UInt, Void> = try source.tryRfold(count) { (left: Swift.UInt, item: Source) throws(Panic) in
                guard try only(item) != nil else { return .proceed(left) }
                return left == 1 ? .stop(()) : .proceed(left - 1)
            }
            guard case .proceed(let left) = flow else { return 0 }
            return left
        }
        let flow: Flow<Swift.UInt, Void> = try innerTryRfold(count) { (left: Swift.UInt, iterator: Iter<Item>) throws(Panic) in
            let remaining = try iterator.advanceBackBy(left, at: StdLocations.current.iterators.flattenCompatAdvanceBackByAdvanceBackBy)
            return remaining == 0 ? .stop(()) : .proceed(remaining)
        }
        guard case .proceed(let left) = flow else { return 0 }
        return left
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        if oneShot {
            return try source.fold(0) { (counted: Swift.UInt, item: Source) throws(Panic) in
                try only(item) == nil ? counted : try Integer<Swift.UInt>.add(
                    counted, 1, at: StdLocations.current.iterators.iteratorCountAdd)
            }
        }
        return try innerFold(0) { (counted: Swift.UInt, iterator: Iter<Item>) throws(Panic) in
            try Integer<Swift.UInt>.add(
                counted, try iterator.count(at: StdLocations.current.iterators.flattenCountInner),
                at: StdLocations.current.iterators.flattenCountIteratorAdd)
        }
    }

    override func lastImpl() throws(Panic) -> Item? {
        if oneShot {
            return try source.fold(nil) { (last: Item?, item: Source) throws(Panic) in try only(item) ?? last }
        }
        return try innerFold(nil) { (last: Item?, iterator: Iter<Item>) throws(Panic) in try iterator.last(at: StdLocations.current.iterators.flattenLastInner) ?? last }
    }
}

/// Which end of an iterator is stepped.
enum End {
    case front
    case back
}

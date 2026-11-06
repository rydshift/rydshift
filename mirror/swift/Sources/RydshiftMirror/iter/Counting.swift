// The adapters that count what they take of an iterator: `enumerate`, `take`, `skip`, `step_by`.

public final class EnumerateIter<Source>: Iter<(Swift.UInt, Source)> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlace: VecBuffer? { source.inPlace }

    let source: Iter<Source>
    var counted: Swift.UInt = 0

    init(_ source: Iter<Source>) {
        self.source = source
    }

    public typealias Item = (Swift.UInt, Source)

    /// The drop: what it adapts, as its Rust type's fields drop.
    override public func drop() throws(Panic) {
        try source.drop()
    }

    override public func next() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        let index = counted
        counted = try Integer<Swift.UInt>.add(
            counted, 1, at: StdLocations.current.iterators.enumerateNextAdd)
        return (index, value)
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard let value = try source.nth(index) else { return nil }
        let position = try Integer<Swift.UInt>.add(
            counted, index, at: StdLocations.current.iterators.enumerateNthPositionAdd)
        counted = try Integer<Swift.UInt>.add(
            position, 1, at: StdLocations.current.iterators.enumerateNthCountAdd)
        return (position, value)
    }

    /// As Rust's: what is counted and what is left once the item is taken, which Rust adds
    /// without overflow checks, as it does in `nth_back`, `rfold` and `try_rfold`.
    override public func nextBack() throws(Panic) -> Item? {
        guard let value = try source.nextBack() else { return nil }
        return (counted &+ (try source.len()), value)
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard let value = try source.nthBack(index) else { return nil }
        return (counted &+ (try source.len()), value)
    }

    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        let left = try source.advanceBy(count)
        counted = try Integer<Swift.UInt>.add(
            counted, count &- left,
            at: StdLocations.current.iterators.enumerateAdvanceByAdd)
        return left
    }

    override public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count)
    }

    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
    override public func count() throws(Panic) -> Swift.UInt {
        try source.count(at: StdLocations.current.iterators.enumerateCountSource)
    }
    override public var trustedLen: Swift.Bool { source.trustedLen }
    override public var access: Access { source.access }
    override public var sideEffects: Swift.Bool { source.sideEffects }

    override public func item(at index: Swift.UInt) throws(Panic) -> Item {
        let value = try source.item(at: index)
        // The trusted-random-access contract guarantees this does not overflow, as Rust's.
        return (counted &+ index, value)
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var index = counted
        return try source.fold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            let folded = try folder(accumulated, (index, value))
            index = try Integer<Swift.UInt>.add(
                index, 1, at: StdLocations.current.iterators.enumerateFoldAdd)
            return folded
        }
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            let folded = try folder(accumulated, (counted, value))
            counted = try Integer<Swift.UInt>.add(
                counted, 1, at: StdLocations.current.iterators.enumerateTryFoldAdd)
            return folded
        }
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var index = counted &+ (try source.len())
        return try source.rfold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            index &-= 1
            return try folder(accumulated, (index, value))
        }
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var index = counted &+ (try source.len())
        return try source.tryRfold(initial) { (accumulated: Accumulated, value: Source) throws(Panic) in
            index &-= 1
            return try folder(accumulated, (index, value))
        }
    }
}

public final class TakeIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlace: VecBuffer? { source.inPlace }

    let source: Iter<Item>
    var remaining: Swift.UInt

    init(_ source: Iter<Item>, _ count: Swift.UInt) {
        self.source = source
        remaining = count
    }

    /// Rust's `Take<Repeat<T>>` is double-ended of its own, and knows its length.
    var repeats: Swift.Bool { source is Repeat<Item> }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override public func drop() throws(Panic) {
        try source.drop()
    }

    override public func next() throws(Panic) -> Item? {
        guard remaining != 0 else { return nil }
        remaining -= 1
        return try source.next()
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        if remaining > index {
            remaining -= index + 1
            return try source.nth(index)
        }
        if remaining > 0 {
            if let passed = try source.nth(remaining - 1) { try discard(passed) }
            remaining = 0
        }
        return nil
    }

    override public func count() throws(Panic) -> Swift.UInt {
        guard remaining != 0 else { return 0 }
        return remaining - (try source.advanceBy(remaining))
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        guard remaining != 0 else { return (0, 0) }
        let (lower, upper) = try source.sizeHint()
        let bound = upper.map { (known: Swift.UInt) in Swift.min(known, remaining) } ?? remaining
        return (Swift.min(lower, remaining), bound)
    }

    override public func len() throws(Panic) -> Swift.UInt {
        repeats ? remaining : try super.len()
    }

    override public var trustedLen: Swift.Bool { source.trustedLen }

    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        let wanted = Swift.min(remaining, count)
        let advanced = wanted - (try source.advanceBy(wanted))
        remaining -= advanced
        return count - advanced
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard remaining != 0 else { return .proceed(initial) }
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryFold(initial) {
            (accumulated: Accumulated, item: Item) throws(Panic) in
            remaining -= 1
            let folded = try folder(accumulated, item)
            if remaining == 0 { return .stop(folded) }
            switch folded {
            case .proceed(let next): return .proceed(next)
            case .stop(let stop): return .stop(.stop(stop))
            }
        }
        switch flow {
        case .proceed(let accumulated): return .proceed(accumulated)
        case .stop(let inner): return inner
        }
    }

    /// Over an iterator read by position, the items before the end it takes to are read so.
    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if source.access == .coercible {
            var accumulated = initial
            let end = Swift.min(remaining, try source.sizeHint().0)
            var index: Swift.UInt = 0
            while index < end {
                accumulated = try folder(accumulated, try source.item(at: index))
                index += 1
            }
            return accumulated
        }
        return folded(try tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    /// As Rust's: what is past the end it takes to is skipped from the back.
    override public func nextBack() throws(Panic) -> Item? {
        if repeats { return try next() }
        guard remaining != 0 else { return nil }
        let taken = remaining
        remaining -= 1
        return try source.nthBack(saturatingSub(try source.len(), taken))
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        if repeats { return try nth(index) }
        let length = try source.len()
        if remaining > index {
            let skipped = saturatingSub(length, remaining) + index
            remaining -= index + 1
            return try source.nthBack(skipped)
        }
        if length > 0 { _ = try source.passed(try source.nthBack(length - 1)) }
        return nil
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        if repeats { return try tryFold(initial, folder) }
        guard remaining != 0 else { return .proceed(initial) }
        let length = try source.len()
        if length > remaining, !(try source.passed(try source.nthBack(length - remaining - 1))) {
            return .proceed(initial)
        }
        return try source.tryRfold(initial, folder)
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if repeats { return try fold(initial, folder) }
        guard remaining != 0 else { return initial }
        let length = try source.len()
        if length > remaining, !(try source.passed(try source.nthBack(length - remaining - 1))) { return initial }
        return try source.rfold(initial, folder)
    }

    override public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if repeats { return try advanceBy(count) }
        let trimmed = saturatingSub(try source.len(), remaining)
        let wanted = saturatingAdd(trimmed, count)
        let advanced = wanted - (try source.advanceBackBy(wanted)) - trimmed
        remaining -= advanced
        return count - advanced
    }
}

public final class SkipIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlace: VecBuffer? { source.inPlace }

    let source: Iter<Item>
    var skipping: Swift.UInt

    init(_ source: Iter<Item>, _ count: Swift.UInt) {
        self.source = source
        skipping = count
    }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override public func drop() throws(Panic) {
        try source.drop()
    }

    override public func next() throws(Panic) -> Item? {
        guard skipping > 0 else { return try source.next() }
        let skipped = skipping
        skipping = 0
        return try source.nth(skipped)
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard skipping > 0 else { return try source.nth(index) }
        let skipped = skipping
        skipping = 0
        guard let position = checkedAdd(skipped, index) else {
            guard try source.passed(try source.nth(skipped - 1)) else { return nil }
            return try source.nth(index)
        }
        return try source.nth(position)
    }

    override public func count() throws(Panic) -> Swift.UInt {
        if skipping > 0, !(try source.passed(try source.nth(skipping - 1))) { return 0 }
        return try source.count(at: StdLocations.current.iterators.skipCountSource)
    }

    override public func last() throws(Panic) -> Item? {
        if skipping > 0, !(try source.passed(try source.nth(skipping - 1))) { return nil }
        return try source.last(at: StdLocations.current.iterators.skipLastSource)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        let (lower, upper) = try source.sizeHint()
        return (saturatingSub(lower, skipping), upper.map { (known: Swift.UInt) in saturatingSub(known, skipping) })
    }

    override public var trustedLen: Swift.Bool { source.access == .coercible }
    override public var access: Access { source.access }
    override public var sideEffects: Swift.Bool { source.sideEffects }

    /// As Rust's: reading the first item reads, and lets go of, each one it skips.
    override public func item(at index: Swift.UInt) throws(Panic) -> Item {
        if sideEffects && index == 0 {
            var skipped: Swift.UInt = 0
            while skipped < skipping {
                _ = try source.item(at: skipped)
                skipped += 1
            }
        }
        return try source.item(at: index + skipping)
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let skipped = skipping
        skipping = 0
        if skipped > 0, !(try source.passed(try source.nth(skipped - 1))) { return .proceed(initial) }
        return try source.tryFold(initial, folder)
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if skipping > 0, !(try source.passed(try source.nth(skipping - 1))) { return initial }
        return try source.fold(initial, folder)
    }

    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if skipping > 0 && count == 0 { return 0 }
        let skipped = skipping
        let wanted = saturatingAdd(skipped, count)
        let left = try source.advanceBy(wanted)
        let advanced = wanted - left
        var unmet = count - saturatingSub(advanced, skipped)
        skipping = saturatingSub(skipping, advanced)
        if left == 0 && unmet > 0 { unmet = try source.advanceBy(unmet) }
        return unmet
    }

    override public func nextBack() throws(Panic) -> Item? {
        try len() > 0 ? try source.nextBack() : nil
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        let length = try len()
        if index < length { return try source.nthBack(index) }
        if length > 0 { _ = try source.passed(try source.nthBack(length - 1)) }
        return nil
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var left = try len()
        guard left != 0 else { return .proceed(initial) }
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryRfold(initial) {
            (accumulated: Accumulated, item: Item) throws(Panic) in
            left -= 1
            let folded = try folder(accumulated, item)
            if left == 0 { return .stop(folded) }
            switch folded {
            case .proceed(let next): return .proceed(next)
            case .stop(let stop): return .stop(.stop(stop))
            }
        }
        switch flow {
        case .proceed(let accumulated): return .proceed(accumulated)
        case .stop(let inner): return inner
        }
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        let taken = Swift.min(try len(), count)
        guard try source.advanceBackBy(taken) == 0 else {
            try Panics.raise(
                "ExactSizeIterator contract violation",
                at: StdLocations.current.iterators.exactSizeAdvanceBackBy)
        }
        return count - taken
    }
}

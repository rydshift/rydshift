// The adapters that count what they take of an iterator: `enumerate`, `take`, `skip`, `step_by`.

public final class EnumerateIter<Source>: Iter<(Swift.UInt, Source)> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Source>
    var counted: Swift.UInt = 0

    init(_ source: Iter<Source>) {
        self.source = source
    }

    public typealias Item = (Swift.UInt, Source)

    /// The drop: what it adapts, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try source.drop()
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let value = try source.next(at: StdLocations.current.iterators.enumerateNextNext) else { return nil }
        let index = counted
        counted = try Integer<Swift.UInt>.add(
            counted, 1, at: StdLocations.current.iterators.enumerateNextAdd)
        return (index, value)
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard let value = try source.nth(index, at: StdLocations.current.iterators.enumerateNthNth) else { return nil }
        let position = try Integer<Swift.UInt>.add(
            counted, index, at: StdLocations.current.iterators.enumerateNthPositionAdd)
        counted = try Integer<Swift.UInt>.add(
            position, 1, at: StdLocations.current.iterators.enumerateNthCountAdd)
        return (position, value)
    }

    /// As Rust's: what is counted and what is left once the item is taken, which Rust adds
    /// without overflow checks, as it does in `nth_back`, `rfold` and `try_rfold`.
    override func nextBackImpl() throws(Panic) -> Item? {
        guard let value = try source.nextBack(at: StdLocations.current.iterators.enumerateNextBackNextBack) else { return nil }
        return (counted &+ (try source.len(at: StdLocations.current.iterators.enumerateNextBackLen)), value)
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard let value = try source.nthBack(index, at: StdLocations.current.iterators.enumerateNthBackNthBack) else { return nil }
        return (counted &+ (try source.len(at: StdLocations.current.iterators.enumerateNthBackLen)), value)
    }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        let left = try source.advanceBy(count, at: StdLocations.current.iterators.enumerateAdvanceByAdvanceBy)
        counted = try Integer<Swift.UInt>.add(
            counted, count &- left,
            at: StdLocations.current.iterators.enumerateAdvanceByAdd)
        return left
    }

    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count, at: StdLocations.current.iterators.enumerateAdvanceBackByAdvanceBackBy)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint(at: StdLocations.current.iterators.enumerateSizeHintSizeHint) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len(at: StdLocations.current.iterators.enumerateLenLen) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source.isEmpty(at: StdLocations.current.iterators.enumerateIsEmptyIsEmpty) }
    override func countImpl() throws(Panic) -> Swift.UInt {
        try source.count(at: StdLocations.current.iterators.enumerateCountSource)
    }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override var accessImpl: Access { source.access }
    override var sideEffectsImpl: Swift.Bool { source.sideEffects }

    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        let value = try source.item(at: index)
        // The trusted-random-access contract guarantees this does not overflow, as Rust's.
        return (counted &+ index, value)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var index = counted
        return try source.fold(initial, at: StdLocations.current.iterators.enumerateFoldFold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            let folded = try folder(accumulated, (index, value))
            index = try Integer<Swift.UInt>.add(
                index, 1, at: StdLocations.current.iterators.enumerateFoldAdd)
            return folded
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, at: StdLocations.current.iterators.enumerateTryFoldTryFold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            let folded = try folder(accumulated, (counted, value))
            counted = try Integer<Swift.UInt>.add(
                counted, 1, at: StdLocations.current.iterators.enumerateTryFoldAdd)
            return folded
        }
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var index = counted &+ (try source.len(at: StdLocations.current.iterators.enumerateRfoldLen))
        return try source.rfold(initial, at: StdLocations.current.iterators.enumerateRfoldRfold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            index &-= 1
            return try folder(accumulated, (index, value))
        }
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var index = counted &+ (try source.len(at: StdLocations.current.iterators.enumerateTryRfoldLen))
        return try source.tryRfold(initial, at: StdLocations.current.iterators.enumerateTryRfoldTryRfold) { (accumulated: Accumulated, value: Source) throws(Panic) in
            index &-= 1
            return try folder(accumulated, (index, value))
        }
    }
}

public final class TakeIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Item>
    var remaining: Swift.UInt

    init(_ source: Iter<Item>, _ count: Swift.UInt) {
        self.source = source
        remaining = count
    }

    /// Rust's `Take<Repeat<T>>` is double-ended of its own, and knows its length.
    var repeats: Swift.Bool { source is Repeat<Item> }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try source.drop()
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard remaining != 0 else { return nil }
        remaining -= 1
        return try source.next(at: StdLocations.current.iterators.takeNextNext)
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        if remaining > index {
            remaining -= index + 1
            return try source.nth(index, at: StdLocations.current.iterators.takeNthNthIter2)
        }
        if remaining > 0 {
            if let passed = try source.nth(remaining - 1, at: StdLocations.current.iterators.takeNthNthIter1) { try discard(passed) }
            remaining = 0
        }
        return nil
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        guard remaining != 0 else { return 0 }
        return remaining - (try source.advanceBy(remaining, at: StdLocations.current.iterators.takeCountAdvanceBy))
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        guard remaining != 0 else { return (0, 0) }
        let (lower, upper) = try source.sizeHint(at: StdLocations.current.iterators.takeSizeHintSizeHint)
        let bound = upper.map { (known: Swift.UInt) in Swift.min(known, remaining) } ?? remaining
        return (Swift.min(lower, remaining), bound)
    }

    override func lenImpl() throws(Panic) -> Swift.UInt {
        repeats ? remaining : try super.lenImpl()
    }

    override var trustedLenImpl: Swift.Bool { source.trustedLen }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        let wanted = Swift.min(remaining, count)
        let advanced = wanted - (try source.advanceBy(wanted, at: StdLocations.current.iterators.takeAdvanceByAdvanceBy))
        remaining -= advanced
        return count - advanced
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard remaining != 0 else { return .proceed(initial) }
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryFold(initial, at: StdLocations.current.iterators.takeTryFoldTryFold) {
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

    /// As Rust's `for_each`, of a source not read by position: one `try_fold` of the source that
    /// counts down what is left to take.
    override func forEachImpl(_ visitor: (Item) throws(Panic) -> Void) throws(Panic) {
        guard source.access != .coercible else { return try super.forEachImpl(visitor) }
        guard remaining != 0 else { return }
        _ = try source.tryFold(remaining - 1, at: StdLocations.current.iterators.takeForEachTryFold) {
            (more: Swift.UInt, item: Item) throws(Panic) -> Flow<Swift.UInt, Void> in
            try visitor(item)
            return more == 0 ? .stop(()) : .proceed(more - 1)
        }
    }

    /// Over an iterator read by position, the items before the end it takes to are read so.
    override func foldImpl<Accumulated>(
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
    override func nextBackImpl() throws(Panic) -> Item? {
        if repeats { return try next() }
        guard remaining != 0 else { return nil }
        let taken = remaining
        remaining -= 1
        return try source.nthBack(saturatingSub(try source.len(at: StdLocations.current.iterators.takeNextBackLen), taken), at: StdLocations.current.iterators.takeNextBackNthBack)
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        if repeats { return try nth(index) }
        let length = try source.len(at: StdLocations.current.iterators.takeNthBackLen)
        if remaining > index {
            let skipped = saturatingSub(length, remaining) + index
            remaining -= index + 1
            return try source.nthBack(skipped, at: StdLocations.current.iterators.takeNthBackNthBackIter2)
        }
        if length > 0 { _ = try source.passed(try source.nthBack(length - 1, at: StdLocations.current.iterators.takeNthBackNthBackIter1)) }
        return nil
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        if repeats { return try tryFold(initial, folder) }
        guard remaining != 0 else { return .proceed(initial) }
        let length = try source.len(at: StdLocations.current.iterators.takeTryRfoldLen)
        if length > remaining, !(try source.passed(try source.nthBack(length - remaining - 1, at: StdLocations.current.iterators.takeTryRfoldNthBack))) {
            return .proceed(initial)
        }
        return try source.tryRfold(initial, at: StdLocations.current.iterators.takeTryRfoldTryRfold, folder)
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if repeats { return try fold(initial, folder) }
        guard remaining != 0 else { return initial }
        let length = try source.len(at: StdLocations.current.iterators.takeRfoldLen)
        if length > remaining, !(try source.passed(try source.nthBack(length - remaining - 1, at: StdLocations.current.iterators.takeRfoldNthBack))) { return initial }
        return try source.rfold(initial, at: StdLocations.current.iterators.takeRfoldRfold, folder)
    }

    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if repeats { return try advanceBy(count) }
        let trimmed = saturatingSub(try source.len(at: StdLocations.current.iterators.takeAdvanceBackByLen), remaining)
        let wanted = saturatingAdd(trimmed, count)
        let advanced = wanted - (try source.advanceBackBy(wanted, at: StdLocations.current.iterators.takeAdvanceBackByAdvanceBackBy)) - trimmed
        remaining -= advanced
        return count - advanced
    }
}

public final class SkipIter<Item>: Iter<Item> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlaceImpl: VecBuffer? { source.inPlace }

    var source: Iter<Item>
    var skipping: Swift.UInt

    init(_ source: Iter<Item>, _ count: Swift.UInt) {
        self.source = source
        skipping = count
    }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        try source.drop()
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard skipping > 0 else { return try source.next(at: StdLocations.current.iterators.skipNextNext) }
        let skipped = skipping
        skipping = 0
        return try source.nth(skipped, at: StdLocations.current.iterators.skipNextNth)
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard skipping > 0 else { return try source.nth(index, at: StdLocations.current.iterators.skipNthNthIter2) }
        let skipped = skipping
        skipping = 0
        guard let position = checkedAdd(skipped, index) else {
            guard try source.passed(try source.nth(skipped - 1, at: StdLocations.current.iterators.skipNthNthIter3)) else { return nil }
            return try source.nth(index, at: StdLocations.current.iterators.skipNthNthIter1)
        }
        return try source.nth(position, at: StdLocations.current.iterators.skipNthNthIter1)
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        if skipping > 0, !(try source.passed(try source.nth(skipping - 1, at: StdLocations.current.iterators.skipCountNth))) { return 0 }
        return try source.count(at: StdLocations.current.iterators.skipCountSource)
    }

    override func lastImpl() throws(Panic) -> Item? {
        if skipping > 0, !(try source.passed(try source.nth(skipping - 1, at: StdLocations.current.iterators.skipLastNth))) { return nil }
        return try source.last(at: StdLocations.current.iterators.skipLastSource)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let (lower, upper) = try source.sizeHint(at: StdLocations.current.iterators.skipSizeHintSizeHint)
        return (saturatingSub(lower, skipping), upper.map { (known: Swift.UInt) in saturatingSub(known, skipping) })
    }

    override var trustedLenImpl: Swift.Bool { source.access == .coercible }
    override var accessImpl: Access { source.access }
    override var sideEffectsImpl: Swift.Bool { source.sideEffects }

    /// As Rust's: reading the first item reads, and lets go of, each one it skips.
    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        if sideEffects && index == 0 {
            var skipped: Swift.UInt = 0
            while skipped < skipping {
                _ = try source.item(at: skipped)
                skipped += 1
            }
        }
        return try source.item(at: index + skipping)
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        let skipped = skipping
        skipping = 0
        if skipped > 0, !(try source.passed(try source.nth(skipped - 1, at: StdLocations.current.iterators.skipTryFoldNth))) { return .proceed(initial) }
        return try source.tryFold(initial, at: StdLocations.current.iterators.skipTryFoldTryFold, folder)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if skipping > 0, !(try source.passed(try source.nth(skipping - 1, at: StdLocations.current.iterators.skipFoldNth))) { return initial }
        return try source.fold(initial, at: StdLocations.current.iterators.skipFoldFold, folder)
    }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if skipping > 0 && count == 0 { return 0 }
        let skipped = skipping
        let wanted = saturatingAdd(skipped, count)
        let left = try source.advanceBy(wanted, at: StdLocations.current.iterators.skipAdvanceByAdvanceByIter1)
        let advanced = wanted - left
        var unmet = count - saturatingSub(advanced, skipped)
        skipping = saturatingSub(skipping, advanced)
        if left == 0 && unmet > 0 { unmet = try source.advanceBy(unmet, at: StdLocations.current.iterators.skipAdvanceByAdvanceByIter2) }
        return unmet
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        try len() > 0 ? try source.nextBack(at: StdLocations.current.iterators.skipNextBackNextBack) : nil
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        let length = try len()
        if index < length { return try source.nthBack(index, at: StdLocations.current.iterators.skipNthBackNthBackIter2) }
        if length > 0 { _ = try source.passed(try source.nthBack(length - 1, at: StdLocations.current.iterators.skipNthBackNthBackIter1)) }
        return nil
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var left = try len()
        guard left != 0 else { return .proceed(initial) }
        let flow: Flow<Accumulated, Flow<Accumulated, Stop>> = try source.tryRfold(initial, at: StdLocations.current.iterators.skipTryRfoldTryRfold) {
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

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        let taken = Swift.min(try len(), count)
        guard try source.advanceBackBy(taken, at: StdLocations.current.iterators.skipAdvanceBackByAdvanceBackBy) == 0 else {
            try Panics.raise(
                "ExactSizeIterator contract violation",
                at: StdLocations.current.iterators.exactSizeAdvanceBackBy)
        }
        return count - taken
    }
}

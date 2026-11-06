/// `zip`. Where the standard library may read both sides by position, Rust's reads them so, by
/// a count of its own, and reads no item of the longer side past the shorter's end; where it
/// may read them so only uncoerced, a fold of it does.
public final class ZipIter<Left, Right>: Iter<(Left, Right)> {
    /// `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts.
    override var inPlace: VecBuffer? { left.inPlace }

    public typealias Item = (Left, Right)

    let left: Iter<Left>
    let right: Iter<Right>
    /// How far it has read by position, and how far it reads.
    var index: Swift.UInt = 0
    var length: Swift.UInt = 0
    let positional: Swift.Bool

    init(_ left: Iter<Left>, _ right: Iter<Right>) throws(Panic) {
        self.left = left
        self.right = right
        positional = left.access == .coercible && right.access == .coercible
        if positional {
            length = Swift.min(try left.sizeHint().0, try right.sizeHint().0)
        }
    }

    /// A clone's: the clones of `original`'s sides, read by position as far as it has read.
    init(_ left: Iter<Left>, _ right: Iter<Right>, as original: ZipIter<Left, Right>) {
        self.left = left
        self.right = right
        index = original.index
        length = original.length
        positional = original.positional
    }

    override public var trustedLen: Swift.Bool { left.trustedLen && right.trustedLen }
    override public var access: Access { Swift.min(left.access, right.access) }
    override public var sideEffects: Swift.Bool { left.sideEffects || right.sideEffects }

    override public func item(at position: Swift.UInt) throws(Panic) -> Item {
        let read = index + position
        return (try left.item(at: read), try right.item(at: read))
    }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try left.drop() }) { () throws(Panic) in try right.drop() }
    }

    override public func next() throws(Panic) -> Item? {
        if positional {
            guard index < length else { return nil }
            let read = index
            index += 1
            return (try left.item(at: read), try right.item(at: read))
        }
        guard let first = try left.next() else { return nil }
        // Rust's `Zip` drops the left item it took where the right has none.
        guard let second = try left.guarding(first, { () throws(Panic) in try right.next() }) else {
            try left.discard(first)
            return nil
        }
        return (first, second)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        if positional { return (length - index, length - index) }
        let (leftLower, leftUpper) = try left.sizeHint()
        let (rightLower, rightUpper) = try right.sizeHint()
        let upper: Swift.UInt?
        switch (leftUpper, rightUpper) {
        case (let leftBound?, let rightBound?): upper = Swift.min(leftBound, rightBound)
        case (let bound?, nil), (nil, let bound?): upper = bound
        case (nil, nil): upper = nil
        }
        return (Swift.min(leftLower, rightLower), upper)
    }

    /// Rust's `super_nth`: its own `next`, until the item wanted.
    private func steppedNth(_ index: Swift.UInt) throws(Panic) -> Item? {
        var wanted = index
        while let item = try next() {
            if wanted == 0 { return item }
            try discard(item)
            wanted -= 1
        }
        return nil
    }

    override public func nth(_ wanted: Swift.UInt) throws(Panic) -> Item? {
        guard positional else { return try steppedNth(wanted) }
        let skipped = Swift.min(wanted, length - index)
        let end = index + skipped
        while index < end {
            let read = index
            index += 1
            if left.sideEffects { _ = try left.item(at: read) }
            if right.sideEffects { _ = try right.item(at: read) }
        }
        return try steppedNth(wanted - skipped)
    }

    override public func nextBack() throws(Panic) -> Item? {
        if positional {
            guard index < length else { return nil }
            let previous = length
            length -= 1
            // The longer side's items past the shorter's end are taken from the back first, once.
            if left.sideEffects || right.sideEffects {
                let leftSize = try left.sizeHint().0
                let rightSize = try right.sizeHint().0
                if leftSize != rightSize && (previous == leftSize || previous == rightSize) {
                    if left.sideEffects && leftSize > previous {
                        for _ in 0..<(leftSize - previous) { _ = try left.passed(try left.nextBack()) }
                    }
                    if right.sideEffects && rightSize > previous {
                        for _ in 0..<(rightSize - previous) { _ = try right.passed(try right.nextBack()) }
                    }
                }
            }
            return (try left.item(at: length), try right.item(at: length))
        }
        let leftLength = try left.len()
        let rightLength = try right.len()
        if leftLength > rightLength {
            for _ in 0..<(leftLength - rightLength) { _ = try left.passed(try left.nextBack()) }
        } else if rightLength > leftLength {
            for _ in 0..<(rightLength - leftLength) { _ = try right.passed(try right.nextBack()) }
        }
        switch (try left.nextBack(), try right.nextBack()) {
        case (let first?, let second?): return (first, second)
        case (nil, nil): return nil
        case (_?, nil), (nil, _?):
            try Panics.raise(
                "internal error: entered unreachable code",
                at: StdLocations.current.iterators.zipNextBackMismatch)
        }
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard left.access >= .positional && right.access >= .positional else {
            return try super.fold(initial, folder)
        }
        let end = positional
            ? length - index : Swift.min(try left.sizeHint().0, try right.sizeHint().0)
        var accumulated = initial
        var read: Swift.UInt = 0
        while read < end {
            accumulated = try folder(accumulated, try item(at: read))
            read += 1
        }
        return accumulated
    }
}

/// `chain`: the first iterator until it ends from the front, then the second, each let go of
/// once it ends.
public final class ChainIter<Item>: Iter<Item> {
    var first: Iter<Item>?
    var second: Iter<Item>?
    let trusted: Swift.Bool

    init(_ first: Iter<Item>, _ second: Iter<Item>) {
        self.first = first
        self.second = second
        trusted = first.trustedLen && second.trustedLen
    }

    /// A clone's: the clones of what `original` still holds.
    init(_ first: Iter<Item>?, _ second: Iter<Item>?, as original: ChainIter<Item>) {
        self.first = first
        self.second = second
        trusted = original.trusted
    }

    override public var trustedLen: Swift.Bool { trusted }

    /// The drop: what it adapts, as its Rust type's fields drop.
    override public func drop() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try first?.drop() }) { () throws(Panic) in try second?.drop() }
    }

    override public func next() throws(Panic) -> Item? {
        if let running = first {
            if let value = try running.next() { return value }
            first = nil
            try running.drop()
        }
        return try second?.next()
    }

    override public func nextBack() throws(Panic) -> Item? {
        if let running = second {
            if let value = try running.nextBack() { return value }
            second = nil
            try running.drop()
        }
        return try first?.nextBack()
    }

    override public func count() throws(Panic) -> Swift.UInt {
        let firstCount = try first?.count(at: StdLocations.current.iterators.chainCountFirst) ?? 0
        let secondCount = try second?.count(at: StdLocations.current.iterators.chainCountSecond) ?? 0
        return try Integer<Swift.UInt>.add(
            firstCount, secondCount, at: StdLocations.current.iterators.chainCountAdd)
    }

    override public func last() throws(Panic) -> Item? {
        let firstLast = try first?.last(at: StdLocations.current.iterators.chainLastFirst)
        let secondLast = try second?.last(at: StdLocations.current.iterators.chainLastSecond)
        return secondLast ?? firstLast
    }

    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        var left = count
        if let running = first {
            left = try running.advanceBy(left)
            if left == 0 { return 0 }
            first = nil
            try running.drop()
        }
        return try second?.advanceBy(left) ?? left
    }

    override public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        var left = count
        if let running = second {
            left = try running.advanceBackBy(left)
            if left == 0 { return 0 }
            second = nil
            try running.drop()
        }
        return try first?.advanceBackBy(left) ?? left
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        var wanted = index
        if let running = first {
            let left = try running.advanceBy(wanted)
            if left == 0 {
                if let value = try running.next() { return value }
                wanted = 0
            } else {
                wanted = left
            }
            first = nil
            try running.drop()
        }
        return try second?.nth(wanted)
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        var wanted = index
        if let running = second {
            let left = try running.advanceBackBy(wanted)
            if left == 0 {
                if let value = try running.nextBack() { return value }
                wanted = 0
            } else {
                wanted = left
            }
            second = nil
            try running.drop()
        }
        return try first?.nthBack(wanted)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        switch (first, second) {
        case (let running?, let following?):
            let (firstLower, firstUpper) = try running.sizeHint()
            let (secondLower, secondUpper) = try following.sizeHint()
            var upper: Swift.UInt? = nil
            if let firstBound = firstUpper, let secondBound = secondUpper {
                upper = checkedAdd(firstBound, secondBound)
            }
            return (saturatingAdd(firstLower, secondLower), upper)
        case (let running?, nil): return try running.sizeHint()
        case (nil, let following?): return try following.sizeHint()
        case (nil, nil): return (0, 0)
        }
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        if let running = first { accumulated = try running.fold(accumulated, folder) }
        if let following = second { accumulated = try following.fold(accumulated, folder) }
        return accumulated
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        if let following = second { accumulated = try following.rfold(accumulated, folder) }
        if let running = first { accumulated = try running.rfold(accumulated, folder) }
        return accumulated
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        if let running = first {
            switch try running.tryFold(accumulated, folder) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
            first = nil
            try running.drop()
        }
        if let following = second { return try following.tryFold(accumulated, folder) }
        return .proceed(accumulated)
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        if let following = second {
            switch try following.tryRfold(accumulated, folder) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
            second = nil
            try following.drop()
        }
        if let running = first { return try running.tryRfold(accumulated, folder) }
        return .proceed(accumulated)
    }
}

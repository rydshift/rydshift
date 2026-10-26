// The adapters of `Iterator`, each as Rust's steps the iterator it holds.

public final class MapIter<Source, Item>: Iter<Item> {
    let source: Iter<Source>
    let mapper: (Source) throws(Panic) -> Item

    init(_ source: Iter<Source>, _ mapper: @escaping (Source) throws(Panic) -> Item) {
        self.source = source
        self.mapper = mapper
    }

    override public func next() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        return try mapper(value)
    }

    override public func nextBack() throws(Panic) -> Item? {
        guard let value = try source.nextBack() else { return nil }
        return try mapper(value)
    }

    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
}

public final class FilterIter<Item>: Iter<Item> {
    let source: Iter<Item>
    let predicate: (Item) throws(Panic) -> Swift.Bool

    init(_ source: Iter<Item>, _ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) {
        self.source = source
        self.predicate = predicate
    }

    override public func next() throws(Panic) -> Item? {
        while let value = try source.next() {
            if try predicate(value) { return value }
        }
        return nil
    }

    override public func nextBack() throws(Panic) -> Item? {
        while let value = try source.nextBack() {
            if try predicate(value) { return value }
        }
        return nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }
}

public final class FilterMapIter<Source, Item>: Iter<Item> {
    let source: Iter<Source>
    let mapper: (Source) throws(Panic) -> Item?

    init(_ source: Iter<Source>, _ mapper: @escaping (Source) throws(Panic) -> Item?) {
        self.source = source
        self.mapper = mapper
    }

    override public func next() throws(Panic) -> Item? {
        while let value = try source.next() {
            if let mapped = try mapper(value) { return mapped }
        }
        return nil
    }

    override public func nextBack() throws(Panic) -> Item? {
        while let value = try source.nextBack() {
            if let mapped = try mapper(value) { return mapped }
        }
        return nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }
}

/// `map_while`, and `scan`, whose closure holds the state.
public final class MapWhileIter<Source, Item>: Iter<Item> {
    let source: Iter<Source>
    let mapper: (Source) throws(Panic) -> Item?

    init(_ source: Iter<Source>, _ mapper: @escaping (Source) throws(Panic) -> Item?) {
        self.source = source
        self.mapper = mapper
    }

    override public func next() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        return try mapper(value)
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }
}

public final class EnumerateIter<Source>: Iter<(Swift.UInt, Source)> {
    let source: Iter<Source>
    var count: Swift.UInt = 0

    init(_ source: Iter<Source>) {
        self.source = source
    }

    override public func next() throws(Panic) -> (Swift.UInt, Source)? {
        guard let value = try source.next() else { return nil }
        let index = count
        count = try Integer<Swift.UInt>.add(count, 1)
        return (index, value)
    }

    /// As Rust's: the index is what is counted and what is left once the item is taken.
    override public func nextBack() throws(Panic) -> (Swift.UInt, Source)? {
        guard let value = try source.nextBack() else { return nil }
        return (try Integer<Swift.UInt>.add(count, try source.len()), value)
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> (Swift.UInt, Source)? {
        guard let value = try source.nth(index) else { return nil }
        let position = try Integer<Swift.UInt>.add(count, index)
        count = try Integer<Swift.UInt>.add(position, 1)
        return (position, value)
    }

    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
}

public final class ZipIter<Left, Right>: Iter<(Left, Right)> {
    let left: Iter<Left>
    let right: Iter<Right>

    init(_ left: Iter<Left>, _ right: Iter<Right>) {
        self.left = left
        self.right = right
    }

    override public func next() throws(Panic) -> (Left, Right)? {
        guard let first = try left.next(), let second = try right.next() else { return nil }
        return (first, second)
    }

    /// As Rust's: the longer side's items past the shorter one's end are taken first.
    override public func nextBack() throws(Panic) -> (Left, Right)? {
        let leftLength = try left.len()
        let rightLength = try right.len()
        if leftLength > rightLength {
            for _ in 0..<(leftLength - rightLength) { _ = try left.nextBack() }
        } else if rightLength > leftLength {
            for _ in 0..<(rightLength - leftLength) { _ = try right.nextBack() }
        }
        let first = try left.nextBack()
        let second = try right.nextBack()
        guard let first, let second else { return nil }
        return (first, second)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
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
}

/// `chain`: the first iterator until it ends from the front, then the second, each let go of
/// once it ends.
public final class ChainIter<Item>: Iter<Item> {
    var first: Iter<Item>?
    var second: Iter<Item>?

    init(_ first: Iter<Item>, _ second: Iter<Item>) {
        self.first = first
        self.second = second
    }

    override public func next() throws(Panic) -> Item? {
        if let running = first {
            if let value = try running.next() { return value }
            first = nil
        }
        return try second?.next()
    }

    override public func nextBack() throws(Panic) -> Item? {
        if let running = second {
            if let value = try running.nextBack() { return value }
            second = nil
        }
        return try first?.nextBack()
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
}

public final class TakeIter<Item>: Iter<Item> {
    let source: Iter<Item>
    var remaining: Swift.UInt

    init(_ source: Iter<Item>, _ count: Swift.UInt) {
        self.source = source
        remaining = count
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
            _ = try source.nth(remaining - 1)
            remaining = 0
        }
        return nil
    }

    /// As Rust's: what is past the end it takes to is skipped from the back.
    override public func nextBack() throws(Panic) -> Item? {
        guard remaining != 0 else { return nil }
        let taken = remaining
        remaining -= 1
        let length = try source.len()
        return try source.nthBack(length > taken ? length - taken : 0)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        guard remaining != 0 else { return (0, 0) }
        let (lower, upper) = try source.sizeHint()
        return (Swift.min(lower, remaining), upper.map { (bound: Swift.UInt) in Swift.min(bound, remaining) } ?? remaining)
    }
}

public final class SkipIter<Item>: Iter<Item> {
    let source: Iter<Item>
    var skipping: Swift.UInt

    init(_ source: Iter<Item>, _ count: Swift.UInt) {
        self.source = source
        skipping = count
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
            guard try source.nth(skipped - 1) != nil else { return nil }
            return try source.nth(index)
        }
        return try source.nth(position)
    }

    override public func nextBack() throws(Panic) -> Item? {
        try len() > 0 ? try source.nextBack() : nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        let (lower, upper) = try source.sizeHint()
        let left = { (bound: Swift.UInt) -> Swift.UInt in bound > self.skipping ? bound - self.skipping : 0 }
        return (left(lower), upper.map(left))
    }

    override public func len() throws(Panic) -> Swift.UInt {
        let length = try source.len()
        return length > skipping ? length - skipping : 0
    }
}

public final class TakeWhileIter<Item>: Iter<Item> {
    let source: Iter<Item>
    let predicate: (Item) throws(Panic) -> Swift.Bool
    var finished = false

    init(_ source: Iter<Item>, _ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) {
        self.source = source
        self.predicate = predicate
    }

    override public func next() throws(Panic) -> Item? {
        guard !finished, let value = try source.next() else { return nil }
        if try predicate(value) { return value }
        finished = true
        return nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        finished ? (0, 0) : (0, try source.sizeHint().1)
    }
}

public final class SkipWhileIter<Item>: Iter<Item> {
    let source: Iter<Item>
    let predicate: (Item) throws(Panic) -> Swift.Bool
    var skipped = false

    init(_ source: Iter<Item>, _ predicate: @escaping (Item) throws(Panic) -> Swift.Bool) {
        self.source = source
        self.predicate = predicate
    }

    override public func next() throws(Panic) -> Item? {
        while let value = try source.next() {
            if skipped { return value }
            if !(try predicate(value)) {
                skipped = true
                return value
            }
        }
        return nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (0, try source.sizeHint().1) }
}

/// `step_by`: the first item, then each `step`th after it, reached through the source's `nth`.
public final class StepByIter<Item>: Iter<Item> {
    let source: Iter<Item>
    let stepMinusOne: Swift.UInt
    var firstTake = true

    init(_ source: Iter<Item>, _ step: Swift.UInt) throws(Panic) {
        guard step != 0 else { try Panics.raise("assertion failed: step != 0") }
        self.source = source
        stepMinusOne = step - 1
    }

    override public func next() throws(Panic) -> Item? {
        let skipped = firstTake ? 0 : stepMinusOne
        firstTake = false
        return try source.nth(skipped)
    }

    override public func nextBack() throws(Panic) -> Item? {
        let remainder = try source.len() % (stepMinusOne + 1)
        let skipped = firstTake ? (remainder == 0 ? stepMinusOne : remainder - 1) : remainder
        return try source.nthBack(skipped)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        let step = stepMinusOne + 1
        let counted = { (length: Swift.UInt) -> Swift.UInt in
            self.firstTake ? (length == 0 ? 0 : 1 + (length - 1) / step) : length / step
        }
        let (lower, upper) = try source.sizeHint()
        return (counted(lower), upper.map(counted))
    }
}

public final class RevIter<Item>: Iter<Item> {
    let source: Iter<Item>

    init(_ source: Iter<Item>) {
        self.source = source
    }

    override public func next() throws(Panic) -> Item? { try source.nextBack() }
    override public func nextBack() throws(Panic) -> Item? { try source.next() }
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nthBack(index) }
    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }
    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
}

public final class InspectIter<Item>: Iter<Item> {
    let source: Iter<Item>
    let inspector: (Item) throws(Panic) -> Void

    init(_ source: Iter<Item>, _ inspector: @escaping (Item) throws(Panic) -> Void) {
        self.source = source
        self.inspector = inspector
    }

    override public func next() throws(Panic) -> Item? {
        guard let value = try source.next() else { return nil }
        try inspector(value)
        return value
    }

    override public func nextBack() throws(Panic) -> Item? {
        guard let value = try source.nextBack() else { return nil }
        try inspector(value)
        return value
    }

    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
}

/// `fuse`: the iterator until it ends, and nothing after.
public final class FuseIter<Item>: Iter<Item> {
    var source: Iter<Item>?

    init(_ source: Iter<Item>) {
        self.source = source
    }

    override public func next() throws(Panic) -> Item? {
        guard let running = source else { return nil }
        if let value = try running.next() { return value }
        source = nil
        return nil
    }

    override public func nextBack() throws(Panic) -> Item? {
        guard let running = source else { return nil }
        if let value = try running.nextBack() { return value }
        source = nil
        return nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        guard let running = source else { return (0, 0) }
        return try running.sizeHint()
    }

    override public func len() throws(Panic) -> Swift.UInt {
        guard let running = source else { return 0 }
        return try running.len()
    }
}

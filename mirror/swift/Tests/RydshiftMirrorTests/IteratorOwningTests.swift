import Testing

@testable import RydshiftMirror

/// What a test's closures, keys, items and iterators record as they are dropped, in order.
private final class OwnedDrops {
    var log: [Swift.String] = []

    /// The drop of an item, recorded as `item <n>`.
    var item: (Int32) throws(Panic) -> Void {
        { (item: Int32) throws(Panic) in self.log.append("item \(item)") }
    }

    /// The drop of a key, recorded as `key <n>`.
    var key: (Int32) throws(Panic) -> Void {
        { (key: Int32) throws(Panic) in self.log.append("key \(key)") }
    }

    /// A closure that owns a value with a destructor, which records `closure` as it drops.
    func doubling() -> RydshiftMirror.Owning<Int32, Int32> {
        RydshiftMirror.Owning<Int32, Int32>(
            { (value: Int32) throws(Panic) -> Int32 in value * 2 },
            drop: { () throws(Panic) in self.log.append("closure") })
    }
}

/// An iterator of the program's: it counts down from its value to zero.
private enum CountingDown: IteratorImplWitness {
    typealias Value = Int32
    typealias Item = Int32

    /// What each `count` took and dropped of the countdowns it stepped.
    nonisolated(unsafe) static var taken: [Int32] = []

    static func _dropItem(_ item: Int32) throws(Panic) {}
    static func _dropValue(_ iterator: Int32) throws(Panic) { taken.append(iterator) }

    static func next(_ iterator: MutRef<Int32>) throws(Panic) -> Int32? {
        guard iterator.value > 0 else { return nil }
        iterator.value -= 1
        return iterator.value
    }
}

@Test(.stdLocations) func anAdapterDropsTheClosureItHoldsAfterWhatItAdapts() throws {
    let drops = OwnedDrops()
    let doubling = drops.doubling()
    let mapped = Elements<Int32>([1, 2, 3], .sequential).dropping(drops.item)
        .map { (value: Int32) throws(Panic) in try doubling.call(value) }.holding(doubling)
    #expect(try mapped.next() == 2)
    try mapped.drop()
    #expect(drops.log == ["item 2", "item 3", "closure"])
    try mapped.drop()
    #expect(drops.log == ["item 2", "item 3", "closure"])
}

@Test(.stdLocations) func aFlatMapDropsItsClosureBeforeItsInnerIterators() throws {
    let drops = OwnedDrops()
    let doubling = drops.doubling()
    let flattened = Elements<Int32>([1, 2], .sequential).flatMap(
        { (value: Int32) throws(Panic) in try doubling.call(value) },
        { (count: Int32) throws(Panic) -> Iter<Int32> in
            RydshiftMirror.SteppedOwning<CountingDown>(count) { (left: Int32) throws(Panic) in
                drops.log.append("inner at \(left)")
            }
        }, .many, keeps: false
    ).holding(doubling)
    #expect(try flattened.next() == 1)
    try flattened.drop()
    #expect(drops.log == ["closure", "inner at 1"])
}

@Test(.stdLocations) func aFlatteningDropsEachInnerIteratorOnceItEnds() throws {
    let drops = OwnedDrops()
    let flattened = Elements<Int32>([1, 2], .sequential).flatten(
        { (count: Int32) throws(Panic) -> Iter<Int32> in
            RydshiftMirror.SteppedOwning<CountingDown>(count) { (left: Int32) throws(Panic) in
                drops.log.append("inner at \(left)")
            }
        }, .many, keeps: false)
    #expect(try flattened.next() == 0)
    #expect(try flattened.next() == 1)
    #expect(drops.log == ["inner at 0"])
    #expect(try flattened.collectVec().elements == [0])
    #expect(drops.log == ["inner at 0", "inner at 0"])
    let folded = Elements<Int32>([2, 1], .sequential).flatten(
        { (count: Int32) throws(Panic) -> Iter<Int32> in
            RydshiftMirror.SteppedOwning<CountingDown>(count) { (left: Int32) throws(Panic) in
                drops.log.append("folded at \(left)")
            }
        }, .many, keeps: false)
    CountingDown.taken = []
    #expect(try folded.count() == 3)
    #expect(CountingDown.taken == [0, 0])
}

@Test(.stdLocations) func aScanIsClonedWithTheStateItHolds() throws {
    let scanned = Elements<Int32>([1, 2, 3, 4], .positional).scan(Int32(0)) {
        (total: MutRef<Int32>, value: Int32) throws(Panic) -> Int32? in
        total.value += value
        return total.value
    }
    #expect(try scanned.next() == 1)
    #expect(try scanned.next() == 3)
    let copy = try ScanIter<Int32, Int32, Int32>.Clone<IterClone<Int32, Elements<Int32>.Clone>, Copied<Int32>>
        .clone(scanned, at: testPanicLocation)
    #expect(try scanned.collectVec().elements == [6, 10])
    #expect(try copy.collectVec().elements == [6, 10])
}

@Test(.stdLocations) func anIteratorOfTheProgramsIsClonedByItsOwnImpl() throws {
    let held: Iter<Int32> = RydshiftMirror.Stepped<CountingDown>(3)
    #expect(try held.next() == 2)
    let copy = try SteppedClone<Int32, Copied<Int32>>.clone(held, at: testPanicLocation)
    #expect(try held.collectVec().elements == [1, 0])
    #expect(try copy.collectVec().elements == [1, 0])
    let drops = OwnedDrops()
    let owned: Iter<Int32> = RydshiftMirror.SteppedOwning<CountingDown>(2) { (left: Int32) throws(Panic) in
        drops.log.append("countdown at \(left)")
    }
    let ownedCopy = try SteppedClone<Int32, Copied<Int32>>.clone(owned, at: testPanicLocation)
    #expect(try ownedCopy.next() == 1)
    try ownedCopy.drop()
    try owned.drop()
    #expect(drops.log == ["countdown at 1", "countdown at 2"])
}

@Test(.stdLocations) func aChoiceByKeyDropsEachPairKeyFirst() throws {
    let drops = OwnedDrops()
    let largest = try Elements<Int32>([10, 11, 12, 13], .sequential).dropping(drops.item)
        .maxByKey({ (item: Int32) throws(Panic) in item % 3 }, Ordered<Int32>.self, drops.key)
    #expect(largest == 11)
    #expect(drops.log == ["key 1", "item 10", "key 0", "item 12", "key 1", "item 13", "key 2"])
    drops.log = []
    let failed = panicMessage { () throws(Panic) in
        _ = try Elements<Int32>([20, 21, 22], .sequential).dropping(drops.item)
            .minByKey({ (item: Int32) throws(Panic) in
                if item == 22 { try Panics.raise("keyed 22", at: testPanicLocation) }
                return item
            }, Ordered<Int32>.self, drops.key)
    }
    #expect(failed == "keyed 22")
    #expect(drops.log == ["key 21", "item 21", "item 22", "key 20", "item 20"])
}

@Test(.stdLocations) func aSortByKeyDropsBothKeysOfEachComparison() throws {
    let layout = SortLayout(size: 4, copy: true, freeze: true)
    var values: [Int32] = [2, 1]
    var dropped: [Int32] = []
    let dropKey = { (key: Int32) throws(Panic) in dropped.append(key) }
    try Sorts.sortByKey(&values, { (value: Int32) throws(Panic) in value }, Ordered<Int32>.self, layout, dropKey)
    #expect(values == [1, 2])
    #expect(dropped == [2, 1])
}

@Test(.stdLocations) func aCachedSortDropsItsClosureOnceItsKeysAreMade() throws {
    let narrow = SortLayout(size: 8, copy: false, freeze: true)
    let wide = SortLayout(size: 16, copy: false, freeze: true)
    var values: [Int32] = [3, 1, 2]
    var log: [Swift.String] = []
    try Sorts.sortByCachedKey(
        &values, { (value: Int32) throws(Panic) in value }, Ordered<Int32>.self, narrow, wide,
        { (key: Int32) throws(Panic) in log.append("key \(key)") }, { () throws(Panic) in log.append("closure") })
    #expect(values == [1, 2, 3])
    #expect(log == ["closure", "key 1", "key 2", "key 3"])
}

@Test(.stdLocations) func aGatheringIntoAnOptionDropsWhatItBuiltAtANone() throws {
    var abandoned: [Int32] = []
    let gathered = try Elements<Int32?>([1, nil, 3], .sequential).collectOption(
        { (payloads: Iter<Int32>) throws(Panic) in try payloads.collectVec() },
        { (built: Vec<Int32>) throws(Panic) in abandoned = built.elements })
    #expect(gathered == nil)
    #expect(abandoned == [1])
    let whole = try Elements<Int32?>([1, 2], .sequential).collectOption(
        { (payloads: Iter<Int32>) throws(Panic) in try payloads.collectVec() }, nil)
    #expect(whole?.elements == [1, 2])
}

@Test(.stdLocations) func whatAHashTableGivesUpItDropsAsItDrops() throws {
    let drops = OwnedDrops()
    let listed = Listed<Int32>([5, 6, 7]).dropping(drops.item)
    #expect(try listed.next() == 5)
    try listed.drop()
    #expect(drops.log == ["item 6", "item 7"])
}

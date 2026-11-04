import Testing

@testable import RydshiftMirror

/// The drops an iterator of items with a destructor runs, in order.
private final class Dropped {
    var items: [Int32] = []

    /// The drop of an item, which records it.
    var glue: (Int32) throws(Panic) -> Void {
        { (item: Int32) throws(Panic) in self.items.append(item) }
    }

    /// An owning iterator of `items`, as a vector's `into_iter` is.
    func owned(_ items: [Int32]) -> Elements<Int32> {
        Elements(items, .sequential).dropping(glue)
    }
}

@Test(.stdLocations) func anOwningIteratorDropsWhatItStillHolds() throws {
    let dropped = Dropped()
    let iterator = dropped.owned([1, 2, 3, 4])
    #expect(try iterator.next() == 1)
    try iterator.drop()
    #expect(dropped.items == [2, 3, 4])
    try iterator.drop()
    #expect(dropped.items == [2, 3, 4])
}

@Test(.stdLocations) func whatAnIteratorPassesOverIsDropped() throws {
    let dropped = Dropped()
    #expect(try dropped.owned([40, 41, 42, 43]).nth(2) == 42)
    #expect(dropped.items == [40, 41])
    dropped.items = []
    #expect(try dropped.owned([20, 21, 22]).count() == 3)
    #expect(dropped.items == [20, 21, 22])
    dropped.items = []
    #expect(try dropped.owned([30, 31, 32]).last() == 32)
    #expect(dropped.items == [30, 31])
    dropped.items = []
    let found = try dropped.owned([50, 51, 52, 53]).find { (item: Int32) throws(Panic) in item == 52 }
    #expect(found == 52)
    #expect(dropped.items == [50, 51])
}

@Test(.stdLocations) func adaptersDropWhatTheyReject() throws {
    let dropped = Dropped()
    let kept = try dropped.owned([0, 1, 2, 3, 4]).filter { (item: Int32) throws(Panic) in item % 2 == 0 }
        .dropping(dropped.glue).collectVec()
    #expect(kept.elements == [0, 2, 4])
    #expect(dropped.items == [1, 3])
    dropped.items = []
    let prefix = try dropped.owned([90, 91, 92, 93]).takeWhile { (item: Int32) throws(Panic) in item < 92 }
        .dropping(dropped.glue).collectVec()
    #expect(prefix.elements == [90, 91])
    #expect(dropped.items == [92, 93])
    dropped.items = []
    let middle = try dropped.owned([10, 11, 12, 13, 14]).skip(2).dropping(dropped.glue).take(2)
        .dropping(dropped.glue).collectVec()
    #expect(middle.elements == [12, 13])
    #expect(dropped.items == [10, 11, 14])
}

@Test(.stdLocations) func aChoiceDropsTheItemsItDoesNotKeep() throws {
    let dropped = Dropped()
    let largest = try dropped.owned([10, 11, 12]).maxBy { (left: Int32, right: Int32) throws(Panic) in
        left < right ? .Less : left == right ? .Equal : .Greater
    }
    #expect(largest == 12)
    #expect(dropped.items == [10, 11])
    dropped.items = []
    // A comparison that panics drops the later item, then the earlier, then what is left.
    let failed = panicMessage { () throws(Panic) in
        let iterator = dropped.owned([20, 21, 22])
        try Panics.withCleanup({ () throws(Panic) in
            _ = try iterator.maxBy { (_: Int32, _: Int32) throws(Panic) in try Panics.raise("compare", at: testPanicLocation) }
        }) { () throws(Panic) in try iterator.drop() }
    }
    #expect(failed == "compare")
    #expect(dropped.items == [21, 20, 22])
}

@Test(.stdLocations) func aComparisonOfIteratorsDropsEachPair() throws {
    let dropped = Dropped()
    let other = Dropped()
    // Each pair is dropped once compared, until one differs.
    let equal = try dropped.owned([1, 2, 4]).eq(other.owned([1, 3, 4]), Integer<Int32>.PartialEq.self)
    #expect(!equal)
    #expect(dropped.items == [1, 2])
    #expect(other.items == [1, 3])
    dropped.items = []
    other.items = []
    let ordering = try dropped.owned([5, 9]).cmp(other.owned([5, 7]), Integer<Int32>.Ord.self)
    #expect(ordering == .Greater)
    #expect(dropped.items == [5, 9])
    #expect(other.items == [5, 7])
}

@Test(.stdLocations) func aSortednessCheckDropsAsRustsDoes() throws {
    let dropped = Dropped()
    #expect(try !dropped.owned([92, 91, 93]).isSorted(Integer<Int32>.PartialOrd.self))
    // The item out of order, then the one it held as the last.
    #expect(dropped.items == [91, 92])
}

@Test(.stdLocations) func aCollectionThatStopsDropsWhatItGathered() throws {
    let dropped = Dropped()
    let items: Iter<Int32?> = Elements<Int32?>([120, 121, nil, 123], .sequential)
        .dropping { (item: Int32?) throws(Panic) in if let item { dropped.items.append(item) } }
    #expect(try items.collectOptionVec() == nil)
    // What the iterator held, then what was gathered.
    #expect(dropped.items == [123, 120, 121])
}

@Test(.stdLocations) func aZipDropsTheLeftItemTheRightHasNoneFor() throws {
    let left = Dropped()
    let right = Dropped()
    let zipped = try left.owned([1, 2]).zip(right.owned([7]))
    #expect(try zipped.next()?.0 == 1)
    #expect(try zipped.next() == nil)
    #expect(left.items == [2])
    #expect(right.items.isEmpty)
}

@Test(.stdLocations) func aPeekableDropsItsSourceThenWhatItPeekedAt() throws {
    let dropped = Dropped()
    let peekable = dropped.owned([1, 2, 3]).peekable().dropping(dropped.glue)
    #expect(try peekable.peek() == 1)
    try peekable.drop()
    #expect(dropped.items == [2, 3, 1])
}

@Test(.stdLocations) func aSumDropsWhatItsIteratorStillHoldsWhereANoneEndsIt() throws {
    let dropped = Dropped()
    let total = try dropped.owned([1, 2, 3, 4])
        .map { (item: Int32) throws(Panic) -> Int32? in item == 2 ? nil : item }
        .foldSome(0, Integer<Int32>.sumAdd)
    #expect(total == nil)
    #expect(dropped.items == [3, 4])
}

@Test(.stdLocations) func aSumThatOverflowsDropsWhatItsIteratorStillHolds() throws {
    let dropped = Dropped()
    #expect(throws: Panic.self) {
        try dropped.owned([Int32.max, 1, 5]).accumulate(0, Integer<Int32>.sumAdd)
    }
    #expect(dropped.items == [5])
}

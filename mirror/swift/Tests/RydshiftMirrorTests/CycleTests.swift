import Testing

@testable import RydshiftMirror

/// `Clone` of a slice's iterator of `Int32`s, as an adapter holds one.
private typealias Lent = IterClone<Int32, Elements<Int32>.Clone>

/// `Clone` of a range of `Int32`s, as an adapter holds one.
private typealias Ranged = IterClone<Int32, RustRange<Int32>.Clone>

/// The clones `Negating` made, in order.
nonisolated(unsafe) var cycleClones: [Int32] = []

/// `Clone` of an `Int32` that writes down each value it clones, and tells a clone from the
/// value by its sign.
private enum Negating: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        cycleClones.append(value)
        return -value
    }
}

/// The drops of the items of an owning iterator, in order.
private final class CycleDrops {
    var items: [Int32] = []

    var glue: (Int32) throws(Panic) -> Void {
        { (item: Int32) throws(Panic) in self.items.append(item) }
    }
}

@Test(.stdLocations) func aCycleRunsTheIteratorThenAClone() throws {
    let cycled = try Elements<Int32>([1, 2, 3], .coercible).cycle(Lent.self)
    #expect(try taken(cycled.take(7)) == [1, 2, 3, 1, 2, 3, 1])
    // A cycle of what has given some of its items repeats what it had left.
    let started = Elements<Int32>([1, 2, 3], .coercible)
    #expect(try started.next() == 1)
    #expect(try taken(try started.cycle(Lent.self).take(5)) == [2, 3, 2, 3, 2])
}

@Test(.stdLocations) func anEmptyCycleEndsAndAnyOtherNever() throws {
    let empty = try Elements<Int32>([], .coercible).cycle(Lent.self)
    #expect(try empty.next() == nil)
    #expect(try hinted(empty) == [0, 0])
    #expect(try hinted(try RustRange<Int32>(0, 3).cycle(Ranged.self)) == [Swift.UInt.max, nil])
    // What may hold nothing may be either.
    let filtered = Elements<Int32>([1, 2], .coercible).filter { (_: Int32) throws(Panic) in true }
    let cycledFilter = try filtered.cycle(IterClone<Int32, FilterIter<Int32>.Clone<Lent>>.self)
    #expect(try hinted(cycledFilter) == [0, nil])
}

@Test(.stdLocations) func theOriginalIsTheCloneAndEachRoundAClone() throws {
    cycleClones = []
    let owned = Elements<Int32>([1, 2], .sequential)
    let cycled = try owned.cycle(IterClone<Int32, Elements<Int32>.VecCloneEach<Negating>>.self)
    #expect(try taken(cycled.take(5)) == [1, 2, 1, 2, 1])
    #expect(cycleClones == [1, 2, -1, -2, -1, -2])
}

@Test(.stdLocations) func aCycleFoldsRoundAfterRoundAndStopsOnAnEmptyOne() throws {
    let cycled = try Elements<Int32>([1, 2, 3], .coercible).cycle(Lent.self)
    let summed = try cycled.tryFold(Int32(0)) { (sum: Int32, item: Int32) throws(Panic) -> Flow<Int32, Int32> in
        sum + item > 10 ? .stop(sum + item) : .proceed(sum + item)
    }
    guard case .stop(let stopped) = summed else {
        Issue.record("a fold of a cycle ended")
        return
    }
    #expect(stopped == 12)
    #expect(try cycled.next() == 1)
    let empty = try Elements<Int32>([], .coercible).cycle(Lent.self)
    let none = try empty.tryFold(Int32(0)) { (sum: Int32, item: Int32) throws(Panic) -> Flow<Int32, Never> in
        .proceed(sum + item)
    }
    #expect(folded(none) == 0)
}

@Test(.stdLocations) func aCycleAdvancesRoundAfterRound() throws {
    let cycled = try Elements<Int32>([1, 2, 3], .coercible).cycle(Lent.self)
    #expect(try cycled.advanceBy(7) == 0)
    #expect(try cycled.next() == 2)
    #expect(try cycled.nth(4) == 1)
    #expect(try Elements<Int32>([], .coercible).cycle(Lent.self).advanceBy(3) == 3)
}

@Test(.stdLocations) func aCycleDropsTheRoundItEndsAndBothItHolds() throws {
    let drops = CycleDrops()
    let owned = Elements<Int32>([1, 2], .sequential).dropping(drops.glue)
    let cycled = try owned.cycle(IterClone<Int32, Elements<Int32>.VecCloneEach<Copied<Int32>>>.self)
    #expect(try taken(cycled.take(3)) == [1, 2, 1])
    #expect(drops.items.isEmpty)
    try cycled.drop()
    #expect(drops.items == [1, 2, 2])
}

@Test(.stdLocations) func adaptersCycleAsTheirClonesDo() throws {
    typealias Zipped = ZipIter<Int32, Unicode.Scalar>.Clone<Ranged, IterClone<Unicode.Scalar, Chars.Clone>>
    let zipped = try RustRange<Int32>(1, 3).zip(Chars(Str("xyz")))
    let pairs = try taken(try zipped.cycle(IterClone<(Int32, Unicode.Scalar), Zipped>.self).take(5))
    #expect(pairs.map { (pair: (Int32, Unicode.Scalar)) in "\(pair.0)\(pair.1)" } == ["1x", "2y", "1x", "2y", "1x"])
    let chained = RustRange<Int32>(0, 2).chain(RustRange<Int32>(5, 6))
    let cycled = try chained.cycle(IterClone<Int32, ChainIter<Int32>.Clone<Ranged, Ranged>>.self)
    #expect(try taken(try cycled.skip(1).stepBy(2).take(4)) == [1, 0, 5, 1])
}

@Test(.stdLocations) func aCloneOfAPeekableHoldsWhatItPeekedAt() throws {
    let peekable = Elements<Int32>([1, 2, 3], .coercible).peekable()
    #expect(try peekable.peek() == 1)
    let cloned = try Peekable<Int32>.Clone<Lent, Copied<Int32>>.clone(peekable, at: testPanicLocation)
    #expect(try taken(cloned) == [1, 2, 3])
    #expect(try taken(peekable) == [1, 2, 3])
}

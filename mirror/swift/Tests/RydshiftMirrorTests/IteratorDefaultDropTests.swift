import Testing

@testable import RydshiftMirror

/// What an iterator of these tests dropped, in order, and whether dropping an item of 3 panics.
private enum DefaultDropLog {
    nonisolated(unsafe) static var entries: [Swift.String] = []
    nonisolated(unsafe) static var failing = false
}

/// An iterator of the program's: it counts up from its value to 4, and its witness records each
/// item and iterator it drops.
private enum DefaultCountUp: IteratorImplWitness {
    typealias Value = Int32
    typealias Item = Int32

    static func next(_ iterator: MutRef<Int32>) throws(Panic) -> Int32? {
        guard iterator.value < 4 else { return nil }
        iterator.value += 1
        return iterator.value
    }

    static func _dropItem(_ item: Int32) throws(Panic) {
        DefaultDropLog.entries.append("item \(item)")
        if item == 3 && DefaultDropLog.failing { try Panics.raise("item 3 broke", at: testPanicLocation) }
    }

    static func _dropValue(_ iterator: Int32) throws(Panic) {
        DefaultDropLog.entries.append("iterator at \(iterator)")
    }
}

/// What a standard iterator of these tests dropped, in order.
private final class DefaultElementDrops {
    var log: [Swift.String] = []

    var element: (Int32) throws(Panic) -> Void {
        { (element: Int32) throws(Panic) in self.log.append("element \(element)") }
    }
}

@Suite(.serialized) struct IteratorDefaults {
    init() {
        DefaultDropLog.entries = []
        DefaultDropLog.failing = false
    }

    @Test(.stdLocations) func countDropsEachItemThenTheIterator() throws {
        #expect(try DefaultCountUp.count(1) == 3)
        #expect(DefaultDropLog.entries == ["item 2", "item 3", "item 4", "iterator at 4"])
    }

    @Test(.stdLocations) func lastDropsEachItemItPassesThenTheIterator() throws {
        #expect(try DefaultCountUp.last(1) == 4)
        #expect(DefaultDropLog.entries == ["item 2", "item 3", "iterator at 4"])
    }

    @Test(.stdLocations) func nthDropsWhatItSkipsAndLeavesTheIterator() throws {
        var held: Int32 = 0
        let place = MutRef(get: { held }, set: { (written: Int32) in held = written })
        #expect(try DefaultCountUp.nth(place, 1) == 2)
        #expect(held == 2)
        #expect(DefaultDropLog.entries == ["item 1"])
    }

    @Test(.stdLocations) func aCountWhoseItemPanicsDropsTheIteratorAsItUnwinds() {
        DefaultDropLog.failing = true
        let message = panicMessage { () throws(Panic) in _ = try DefaultCountUp.count(1) }
        #expect(message == "item 3 broke")
        #expect(DefaultDropLog.entries == ["item 2", "item 3", "iterator at 3"])
    }

    @Test(.stdLocations) func anOwnedIteratorCountedByItsImplIsNotDroppedAgain() throws {
        let owned = RydshiftMirror.SteppedOwning<DefaultCountUp>(1) { (left: Int32) throws(Panic) in
            DefaultDropLog.entries.append("held at \(left)")
        }
        #expect(try owned.count() == 3)
        try owned.drop()
        #expect(DefaultDropLog.entries == ["item 2", "item 3", "item 4", "iterator at 4"])
    }

    @Test(.stdLocations) func anOwnedIteratorNothingTookIsDroppedByWhatHoldsIt() throws {
        let owned = RydshiftMirror.SteppedOwning<DefaultCountUp>(1) { (left: Int32) throws(Panic) in
            DefaultDropLog.entries.append("held at \(left)")
        }
        #expect(try owned.next() == 2)
        try owned.drop()
        #expect(DefaultDropLog.entries == ["held at 2"])
    }
}

@Test(.stdLocations) func aStandardIteratorCountedThroughABoundIsDropped() throws {
    let drops = DefaultElementDrops()
    let taken = Elements<Int32>([1, 2, 3], .sequential).dropping(drops.element).take(1).dropping(drops.element)
    #expect(try IteratingAs<Int32, TakeIter<Int32>>.count(taken) == 1)
    #expect(drops.log == ["element 1", "element 2", "element 3"])
}

@Test(.stdLocations) func aBorrowedStandardIteratorCountedThroughABoundIsLeftToItsOwner() throws {
    let drops = DefaultElementDrops()
    let taken = Elements<Int32>([1, 2, 3], .sequential).dropping(drops.element).take(1).dropping(drops.element)
    #expect(try IteratingThrough<Int32, TakeIter<Int32>>.count(taken) == 1)
    #expect(drops.log == ["element 1"])
    try taken.drop()
    #expect(drops.log == ["element 1", "element 2", "element 3"])
}

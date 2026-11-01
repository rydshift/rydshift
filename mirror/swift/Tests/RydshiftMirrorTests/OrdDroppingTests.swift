import Testing

@testable import RydshiftMirror

/// `Ord` of `Int32` that keeps Rust's defaults, which compare by `Ordered`.
private enum DefaultChoice: OrdWitness {
    typealias Value = Int32
    typealias Comparing = Ordered<Int32>

    static func cmp(_ value: Int32, _ other: Int32) throws(Panic) -> Ordering {
        Ordering.of(value, other)
    }
}

/// What a choice dropped, in order.
private final class ChoiceDrops {
    var dropped: [Int32] = []

    var glue: (Int32) throws(Panic) -> Void {
        { (value: Int32) throws(Panic) -> Void in self.dropped.append(value) }
    }
}

/// `7` as a type, as a witness generic over a constant is handed it.
private enum Seven: ConstValue {
    static func value() -> UInt32 { 7 }
}

/// What a witness generic at a constant reads of it.
private func given<Given: ConstValue>(_ kind: Given.Type) -> Given.Value {
    Given.value()
}

/// An iterator of the program's to a bound by `Iterator`: the numbers below `Value`'s.
private enum Below: IteratorImplWitness {
    typealias Value = Int32
    typealias Item = Int32

    static func _dropItem(_ item: Int32) throws(Panic) {}
    static func _dropValue(_ iterator: Int32) throws(Panic) {}

    static func next(_ iterator: MutRef<Int32>) throws(Panic) -> Int32? {
        guard iterator.value > 0 else { return nil }
        iterator.value -= 1
        return iterator.value
    }
}

/// The glue of `Below`'s iterator, which records what was left of it.
private enum BelowGlue: DropGlue {
    nonisolated(unsafe) static var left: [Int32] = []

    static func drop(_ value: Int32) throws(Panic) { left.append(value) }
}

@Test func theDefaultChoiceDropsWhatItDoesNotGiveBack() throws {
    let drops = ChoiceDrops()
    #expect(try DefaultChoice.maxDropping(3, 5, drops.glue) == 5)
    #expect(try DefaultChoice.minDropping(3, 5, drops.glue) == 3)
    #expect(drops.dropped == [3, 5])
}

@Test func theDefaultClampDropsTheLastParameterFirst() throws {
    let drops = ChoiceDrops()
    #expect(try DefaultChoice.clampDropping(9, 1, 4, drops.glue) == 4)
    #expect(drops.dropped == [1, 9])
    drops.dropped = []
    #expect(try DefaultChoice.clampDropping(0, 1, 4, drops.glue) == 1)
    #expect(drops.dropped == [4, 0])
    drops.dropped = []
    #expect(try DefaultChoice.clampDropping(2, 1, 4, drops.glue) == 2)
    #expect(drops.dropped == [4, 1])
}

@Test func aClampOfUnorderedBoundsDropsEveryValueAsItPanics() throws {
    let drops = ChoiceDrops()
    let message = panicked { () throws(Panic) -> Int32 in
        try DefaultChoice.clampDropping(2, 5, 1, drops.glue)
    }
    #expect(message == "assertion failed: min <= max")
    #expect(drops.dropped == [1, 5, 2])
}

@Test func aConstantAsATypeGivesItsValue() {
    #expect(given(Seven.self) == 7)
}

@Test func anIterableDropsWhatItsIntoIterMadeByItsGlue() throws {
    BelowGlue.left = []
    var iterator = try GluedIterable<Below, BelowGlue>.intoIter(3)
    let place = MutRef(get: { iterator }, set: { (written: Int32) in iterator = written })
    #expect(try Below.next(place) == 2)
    try GluedIterable<Below, BelowGlue>._dropIntoIter(iterator)
    #expect(BelowGlue.left == [2])
}

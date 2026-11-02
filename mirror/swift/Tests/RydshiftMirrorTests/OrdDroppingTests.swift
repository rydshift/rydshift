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

/// The glue a choice drops with, which records what it dropped, in order.
private enum ChoiceGlue: DropGlue {
    nonisolated(unsafe) static var dropped: [Int32] = []

    static func drop(_ value: Int32) throws(Panic) { dropped.append(value) }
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

/// The choices of a default `Ord`, one at a time, as they share the glue's record.
@Suite(.serialized) struct DefaultChoices {
    init() { ChoiceGlue.dropped = [] }

    @Test(.stdLocations) func theDefaultChoiceDropsWhatItDoesNotGiveBack() throws {
        #expect(try DefaultChoice.maxDropping(3, 5, ChoiceGlue.self) == 5)
        #expect(try DefaultChoice.minDropping(3, 5, ChoiceGlue.self) == 3)
        #expect(ChoiceGlue.dropped == [3, 5])
    }

    @Test(.stdLocations) func theDefaultClampDropsTheLastParameterFirst() throws {
        #expect(try DefaultChoice.clampDropping(9, 1, 4, ChoiceGlue.self, at: testPanicLocation) == 4)
        #expect(ChoiceGlue.dropped == [1, 9])
        ChoiceGlue.dropped = []
        #expect(try DefaultChoice.clampDropping(0, 1, 4, ChoiceGlue.self, at: testPanicLocation) == 1)
        #expect(ChoiceGlue.dropped == [4, 0])
        ChoiceGlue.dropped = []
        #expect(try DefaultChoice.clampDropping(2, 1, 4, ChoiceGlue.self, at: testPanicLocation) == 2)
        #expect(ChoiceGlue.dropped == [4, 1])
    }

    @Test(.stdLocations) func aClampOfUnorderedBoundsDropsEveryValueAsItPanics() throws {
        let message = panicked { () throws(Panic) -> Int32 in
            try DefaultChoice.clampDropping(2, 5, 1, ChoiceGlue.self, at: testPanicLocation)
        }
        #expect(message == "assertion failed: min <= max")
        #expect(ChoiceGlue.dropped == [1, 5, 2])
    }
}

@Test(.stdLocations) func aConstantAsATypeGivesItsValue() {
    #expect(given(Seven.self) == 7)
}

@Test(.stdLocations) func anIterableDropsWhatItsIntoIterMadeByItsGlue() throws {
    BelowGlue.left = []
    var iterator = try GluedIterable<Below, BelowGlue>.intoIter(3)
    let place = MutRef(get: { iterator }, set: { (written: Int32) in iterator = written })
    #expect(try Below.next(place) == 2)
    try GluedIterable<Below, BelowGlue>._dropIntoIter(iterator)
    #expect(BelowGlue.left == [2])
}

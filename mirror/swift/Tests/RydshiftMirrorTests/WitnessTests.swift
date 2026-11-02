import Testing

@testable import RydshiftMirror

/// What the `Debug` of `Witness` writes of `value`.
func debugged<Witness: DebugWitness>(_ value: Witness.Value, _ witness: Witness.Type) throws -> Swift.String {
    let sink = ByteSink()
    _ = try Witness.fmt(value, Formatter(sink))
    return Swift.String(decoding: sink.bytes, as: UTF8.self)
}

/// The calls each comparison of an `Int32` makes, in order.
nonisolated(unsafe) var comparisons: [Swift.String] = []

/// The tests that read `comparisons`, one at a time, since each starts it afresh.
@Suite(.serialized) struct Comparisons {}

/// `PartialOrd` of `Int32` that writes down which of its methods each comparison calls.
enum Counted: PartialOrdWitness {
    typealias Value = Int32
    typealias Other = Int32

    static func partialCmp(_ value: Int32, _ other: Int32, at location: Location) throws(Panic) -> Ordering? {
        comparisons.append("partial_cmp")
        return Ordering.of(value, other)
    }

    static func lt(_ value: Int32, _ other: Int32, at location: Location) throws(Panic) -> Swift.Bool {
        comparisons.append("lt")
        return value < other
    }
}

@Test(.stdLocations) func tuplesAreWrittenAsRustWritesThem() throws {
    typealias Pair = TupleDebug<Integer<Int32>.Debug, Char.Debug>
    #expect(try debugged((1, "a"), Pair.self) == "(1, 'a')")
    #expect(try debugged(Tuple1(5), Tuple1<Int32>.Debug<Integer<Int32>.Debug>.self) == "(5,)")
    #expect(try debugged(Optional<Int32>.none, Option<Int32>.Debug<Integer<Int32>.Debug>.self) == "None")
    #expect(try debugged(Optional(7), Option<Int32>.Debug<Integer<Int32>.Debug>.self) == "Some(7)")
}

/// Three fields, typed: an untyped literal makes Swift pick the protocol's default `lt` over
/// the tuple's own.
typealias Fields = (Int32, Int32, Int32)

extension Comparisons {
    @Test(.stdLocations) func aTupleComparesItsLastFieldByItsOwnComparison() throws {
        typealias Triple = TuplePartialOrd<Counted, Counted, Counted>
        let (low, high): (Fields, Fields) = ((1, 2, 3), (1, 2, 4))
        comparisons = []
        #expect(try Triple.lt(low, high, at: testPanicLocation))
        #expect(comparisons == ["partial_cmp", "partial_cmp", "lt"])
        let (first, second): (Fields, Fields) = ((2, 0, 0), (1, 9, 9))
        comparisons = []
        #expect(!(try Triple.lt(first, second, at: testPanicLocation)))
        #expect(comparisons == ["partial_cmp"])
    }
}

@Test(.stdLocations) func noneIsBeforeEverySome() throws {
    typealias Compared = Option<Int32>.PartialOrd<Integer<Int32>.PartialOrd>
    #expect(try Compared.lt(nil, 0, at: testPanicLocation))
    #expect(try Compared.partialCmp(3, nil, at: testPanicLocation) == .Greater)
    #expect(try Compared.partialCmp(nil, nil, at: testPanicLocation) == .Equal)
    #expect(try Option<Int32>.PartialEq<Integer<Int32>.PartialEq>.eq(4, 4, at: testPanicLocation))
}

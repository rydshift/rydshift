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

@Test func caseMappingsDebugTheirRemainingCharactersAsRustDoes() throws {
    #expect(
        try debugged(Char.toUppercase("ß"), Char.ToUppercaseDebug.self)
            == "ToUppercase(CaseMappingIter(IntoIter(['S', 'S'])))")
    let lower = try debugged(Char.toLowercase("İ"), Char.ToLowercaseDebug.self)
    #expect(lower == "ToLowercase(CaseMappingIter(IntoIter(['i', '\\u{307}'])))")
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

    @Test(.stdLocations) func aTupleOfOneFieldUsesTheFieldsOwnComparison() throws {
        typealias Single = Tuple1<Int32>.PartialOrd<Counted>
        comparisons = []
        #expect(try Single.lt(Tuple1(1), Tuple1(2), at: testPanicLocation))
        #expect(comparisons == ["lt"])
        #expect(
            try Tuple1<Int32>.Ord<Integer<Int32>.Ord>.cmp(Tuple1(3), Tuple1(2)) == .Greater)
    }
}

@Test(.stdLocations) func resultsOrderOkBeforeErr() throws {
    typealias Partial = RustResult<Int32, Int32>.PartialOrd<
        Integer<Int32>.PartialOrd, Integer<Int32>.PartialOrd>
    typealias Total = RustResult<Int32, Int32>.Ord<Integer<Int32>.Ord, Integer<Int32>.Ord>
    #expect(try Partial.partialCmp(.ok(1), .ok(2), at: testPanicLocation) == .Less)
    #expect(try Partial.partialCmp(.ok(3), .err(0), at: testPanicLocation) == .Less)
    #expect(try Total.cmp(.err(4), .err(3)) == .Greater)
}

@Test(.stdLocations) func noneIsBeforeEverySome() throws {
    typealias Compared = Option<Int32>.PartialOrd<Integer<Int32>.PartialOrd>
    #expect(try Compared.lt(nil, 0, at: testPanicLocation))
    #expect(try Compared.partialCmp(3, nil, at: testPanicLocation) == .Greater)
    #expect(try Compared.partialCmp(nil, nil, at: testPanicLocation) == .Equal)
    #expect(try Option<Int32>.PartialEq<Integer<Int32>.PartialEq>.eq(4, 4, at: testPanicLocation))
}

/// A copy by `witness`, as generic code makes one through its bound.
func copiedBy<Witness: CopyWitness>(_ witness: Witness.Type, _ value: Witness.Value) -> Witness.Value {
    Witness.copy(value)
}

// A closure whose copy has its own state is made again by each copy a witness of `Copy` makes,
// alone or inside a tuple, an option or an array.
@Test(.stdLocations) func copyWitnessesMakeAClosureAgain() throws {
    func counter(_ start: Int32) -> RydshiftMirror.Owning<Int32> {
        var count = start
        return RydshiftMirror.Owning({ () throws(Panic) -> Int32 in
            count += 1
            return count
        }, drop: nil, cloned: { () throws(Panic) in counter(count) }, copied: { counter(count) })
    }
    let original = counter(0)
    _ = try original.call()
    let copy = copiedBy(OwningCopy<Int32>.self, original)
    #expect(try copy.call() == 2)
    #expect(try original.call() == 2)
    let pair = copiedBy(TupleCopy<OwningCopy<Int32>, Copied<Int32>>.self, (original, 7))
    #expect(try pair.0.call() == 3)
    #expect(pair.1 == 7)
    let held = copiedBy(Option<RydshiftMirror.Owning<Int32>>.Copy<OwningCopy<Int32>>.self, original)
    #expect(try held?.call() == 3)
    let many = copiedBy(Arrays<RydshiftMirror.Owning<Int32>>.Copy<OwningCopy<Int32>>.self, [original])
    #expect(try many.first?.call() == 3)
    #expect(try original.call() == 3)
    #expect(copiedBy(Copied<Int32>.self, 5) == 5)
}

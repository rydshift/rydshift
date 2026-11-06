import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func aBoxIsWrittenAsItsValue() throws {
    #expect(try debugged(Box(Int32(7)), Box<Int32>.Debug<Integer<Int32>.Debug>.self) == "7")
    let nested = Box(Box(Optional(Int32(-1))))
    typealias Inner = Box<Optional<Int32>>.Debug<Option<Int32>.Debug<Integer<Int32>.Debug>>
    #expect(try debugged(nested, Box<Box<Optional<Int32>>>.Debug<Inner>.self) == "Some(-1)")
}

@Test(.stdLocations) func aClonedBoxHoldsAValueOfItsOwn() throws {
    let original = Box(Vec(elements: [Int32(1), 2]))
    let cloned = try Box<Vec<Int32>>.Clone<Vec<Int32>.Clone<Copied<Int32>>>.clone(original, at: testPanicLocation)
    try cloned.value.push(3)
    #expect(original.value.elements == [1, 2])
    #expect(cloned.value.elements == [1, 2, 3])
    #expect(try Box<Int32>.Default<Integer<Int32>.Default>.default().value == 0)
}

extension Comparisons {
    /// A box compares by its value's own methods, each once, as Rust's impls forward each.
    @Test(.stdLocations) func aBoxComparesByItsValuesMethods() throws {
        comparisons = []
        typealias Boxed = Box<Int32>.PartialOrd<Counted>
        #expect(try Boxed.lt(Box(1), Box(2), at: testPanicLocation))
        #expect(try Boxed.partialCmp(Box(2), Box(2), at: testPanicLocation) == .Equal)
        #expect(comparisons == ["lt", "partial_cmp"])
        typealias Ordered32 = Box<Int32>.Ord<Ordered<Int32>>
        #expect(try Ordered32.cmp(Box(3), Box(1)) == .Greater)
        #expect(try Ordered32.max(Box(4), Box(4)).value == 4)
        #expect(try Box<Int32>.PartialEq<Primitive<Int32>>.ne(Box(1), Box(2)))
    }
}

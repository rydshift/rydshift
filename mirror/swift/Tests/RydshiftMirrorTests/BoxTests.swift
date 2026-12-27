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

@Test(.stdLocations) func boxesThatChangePlacesTakeWhereTheyLieWithThem() {
    let near = Box<UInt32>(1)
    let far = Box<UInt32>(2)
    let (nearAt, farAt) = (near.lying.address, far.lying.address)
    near.swap(with: far)
    #expect((near.value, far.value) == (2, 1))
    #expect((near.lying.address, far.lying.address) == (farAt, nearAt))
    near.swap(with: near)
    #expect(near.lying.address == farAt)
    near.swap(with: far)
    #expect((near.lying.address, far.lying.address) == (nearAt, farAt))
}

@Test(.stdLocations) func aBoxPutInAnothersPlaceLiesWhereItDid() {
    let held = Box<UInt32>(1)
    let heldAt = held.lying.address
    var given: Box<UInt32>? = Box<UInt32>(2)
    let givenAt = given?.lying.address
    let old = held.replace(with: given ?? held)
    given = nil
    #expect((held.value, old.value) == (2, 1))
    #expect((held.lying.address, old.lying.address) == (givenAt, heldAt))
    // The address of a box that is gone is given to no other while one lies there.
    let others = (0 ..< 64).map { Box<UInt32>($0) }
    #expect(!others.contains { $0.lying.address == givenAt })
}

@Test(.stdLocations) func aViewOfABoxMovesTheBoxItIsOf() {
    let source = Box<UInt32>(1)
    let view = source.placed({ Int($0) }, { UInt32($0) })
    let other = Box<Int>(5)
    let otherAt = other.lying.address
    _ = view.replace(with: other)
    #expect((source.value, view.value) == (5, 5))
    #expect((source.lying.address, view.lying.address) == (otherAt, otherAt))
}

@Test(.stdLocations) func aPlaceOfASwappedBoxIsStillTheBoxs() {
    let near = Box<UInt32>(1)
    let far = Box<UInt32>(2)
    near.swap(with: far)
    #expect(near.lying.storage === near)
    #expect(near.lying.at(4).address == near.lying.address + 4)
}

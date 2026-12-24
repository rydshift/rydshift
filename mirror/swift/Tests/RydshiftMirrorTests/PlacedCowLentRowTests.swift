import Testing

@testable import RydshiftMirror

/// A row of `u32`s, four bytes each.
private enum Words: LaidKind {
    static var row: ElementRow { ElementRow(4, 4) }
}

/// `ToOwned` of a slice of `u32`s, which `PlacedCowLentRow` asks only for its types.
private enum OwnedWords: ToOwnedWitness {
    typealias Value = ArraySlice<UInt32>
    typealias Owned = Vec<UInt32>

    static func toOwned(_ value: ArraySlice<UInt32>) -> Vec<UInt32> { Vec(elements: Array(value)) }
    static func borrow(_ owned: Vec<UInt32>) -> ArraySlice<UInt32> { owned.elements[...] }
}

private typealias Lending = PlacedCowLentRow<UInt32, OwnedWords, Words>

@Test(.stdLocations) func aBorrowedRowLendsWhereTheWindowItWasMadeOfLies() throws {
    let vector = Vec(elements: [UInt32(1), 2, 3])
    let start = try #require(vector.laidOut(Words.row).lent.placeAddress?.address)
    let cow: Lending.Value = .Borrowed(MutSlice(vector: vector).window(1..<3).lent)
    #expect(Array(try Lending.deref(cow)) == [2, 3])
    #expect(Array(try Lending.asRef(cow)) == [2, 3])
    #expect(Array(try Lending.borrow(cow)) == [2, 3])
    let held = RawPointers.fixed(cow)
    #expect(try Lending.derefLent(held).placeAddress?.address == start + 4)
    #expect(try Lending.asRefLent(held).placeAddress?.address == start + 4)
    #expect(try Lending.borrowLent(held).placeAddress?.address == start + 4)
}

@Test(.stdLocations) func anOwnedRowLendsWhereItsVectorsElementsLie() throws {
    let vector = Vec(elements: [UInt32(4), 5])
    let start = try #require(vector.laidOut(Words.row).lent.placeAddress?.address)
    let cow: Lending.Value = .Owned(vector)
    #expect(Array(try Lending.deref(cow)) == [4, 5])
    #expect(try Lending.derefLent(RawPointers.fixed(cow)).placeAddress?.address == start)
}

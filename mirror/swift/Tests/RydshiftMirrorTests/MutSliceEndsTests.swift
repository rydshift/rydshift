import Testing

@testable import RydshiftMirror

@Test func splittingTheFirstElementOffAWindowKeepsTheRestInTheSameStorage() throws {
    let vector = Vec<Int32>(elements: [1, 2, 3, 4])
    let slice = MutSlice(vector: vector)
    let (first, rest) = try #require(slice.splitFirstValue())
    #expect(first == 1)
    #expect(Array(rest.shared) == [2, 3, 4])
    rest[0] = 20
    #expect(vector.elements == [1, 20, 3, 4])
    let (last, before) = try #require(rest.splitLastValue())
    #expect(last == 4)
    before[1] = 30
    #expect(vector.elements == [1, 20, 30, 4])
}

@Test func splittingAnEndOffGivesThePlaceOfThatElement() throws {
    let vector = Vec<Int32>(elements: [5, 6, 7])
    let slice = MutSlice(vector: vector)
    let (first, after) = try #require(slice.splitFirstPlace())
    #expect(first.value == 5)
    #expect(Array(after) == [6, 7])
    let (last, before) = try #require(slice.splitLastPlace())
    last.value = 70
    #expect(Array(before) == [5, 6])
    #expect(vector.elements == [5, 6, 70])
}

@Test func anEmptyWindowHasNoEndToSplitOff() {
    let slice = MutSlice(vector: Vec<Int32>(elements: []))
    #expect(slice.splitFirstPlace() == nil)
    #expect(slice.splitLastPlace() == nil)
    #expect(slice.splitFirstValue() == nil)
    #expect(slice.splitLastValue() == nil)
}

import Testing

@testable import RydshiftMirror

/// The clones a `Clone` of an `Int32` made, in order.
nonisolated(unsafe) var clones: [Int32] = []

/// `Clone` of an `Int32` that writes down each value it clones, and tells a clone from the
/// value by its sign.
enum Recorded: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32) throws(Panic) -> Int32 {
        clones.append(value)
        return -value
    }
}

/// What writes down clones, one test at a time, since they share the record.
@Suite(.serialized) struct Cloning {
    @Test func aRepeatedValueIsClonedThenMovedInLast() throws {
        clones = []
        #expect(try Vec<Int32>.fromElem(7, 3, Recorded.self).elements == [-7, -7, 7])
        #expect(clones == [7, 7])
        #expect(try Vec<Int32>.fromElem(7, 1, Recorded.self).elements == [7])
        #expect(try Vec<Int32>.fromElem(7, 0, Recorded.self).elements.isEmpty)
        #expect(clones == [7, 7])
    }

    @Test func aJoinClonesEachPartThenTheSeparatorBeforeTheNext() throws {
        clones = []
        let vectors: ArraySlice<Vec<Int32>> = [Vec(elements: [1, 2]), Vec(elements: [3])]
        #expect(try Slices<Vec<Int32>>.join(vectors, 9, Recorded.self).elements == [-1, -2, -9, -3])
        #expect(clones == [1, 2, 9, 3])
        clones = []
        let slices: ArraySlice<ArraySlice<Int32>> = [[1], [], [2]]
        let separator: ArraySlice<Int32> = [8, 9]
        let joined = try Slices<ArraySlice<Int32>>.joinSlice(slices, separator, Recorded.self)
        #expect(joined.elements == [-1, -8, -9, -8, -9, -2])
        #expect(clones == [1, 8, 9, 8, 9, 2])
        let empty = ArraySlice<Vec<Int32>>()
        #expect(try Slices<Vec<Int32>>.join(empty, 9, Recorded.self).elements.isEmpty)
        #expect(clones == [1, 8, 9, 8, 9, 2])
    }
}

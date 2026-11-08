import Testing

@testable import RydshiftMirror

/// The clones a `Clone` of an `Int32` made, in order.
nonisolated(unsafe) var clones: [Int32] = []

/// `Clone` of an `Int32` that writes down each value it clones, and tells a clone from the
/// value by its sign.
enum Recorded: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        clones.append(value)
        return -value
    }
}

/// `Recorded`, which panics at the third clone.
enum RecordedTwice: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        if clones.count == 2 { try Panics.raise("third clone", at: testPanicLocation) }
        clones.append(value)
        return -value
    }
}

/// `Clone` of an `Int32` that panics on zero, and tells a clone from the value by its sign.
enum PanicsOnZero: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        if value == 0 { try Panics.raise("clone of zero", at: testPanicLocation) }
        return -value
    }
}

/// The drops of the elements of a vector, in order.
private final class ElementDrops {
    var dropped: [Int32] = []

    var glue: (Int32) throws(Panic) -> Void {
        { (element: Int32) throws(Panic) in self.dropped.append(element) }
    }
}

@Test(.stdLocations) func aCloneThatPanicsDropsTheClonesMadeBeforeItInOrder() throws {
    let drops = ElementDrops()
    let vector = Vec<Int32>(elements: [1, 2, 0, 3])
    let failed = panicked { () throws(Panic) in try Vec<Int32>.cloned(vector.elements, PanicsOnZero.self, .unknown, drops.glue) }
    #expect(failed == "clone of zero")
    #expect(drops.dropped == [-1, -2])
    #expect(try Vec<Int32>.cloned(vector.elements[0..<2], PanicsOnZero.self, .unknown, drops.glue).elements == [-1, -2])
    #expect(drops.dropped == [-1, -2])
    #expect(try Vec<Int32>.Clone<PanicsOnZero>.clone(Vec(elements: [4, 5]), at: testPanicLocation).elements == [-4, -5])
    #expect(panicked { () throws(Panic) in try Vec<Int32>.Clone<PanicsOnZero>.clone(vector, at: testPanicLocation) } == "clone of zero")
}

/// What writes down clones, one test at a time, since they share the record.
@Suite(.serialized) struct Cloning {
    @Test(.stdLocations) func aRepeatedValueWhoseClonePanicsDropsTheValueThenTheClonesMade() throws {
        clones = []
        let drops = ElementDrops()
        let failed = panicked { () throws(Panic) in try Vec<Int32>.fromElem(7, 5, RecordedTwice.self, .unknown, drops.glue) }
        #expect(failed == "third clone")
        #expect(drops.dropped == [7, -7, -7])
        drops.dropped = []
        clones = []
        #expect(try Vec<Int32>.fromElem(7, 0, Recorded.self, .unknown, drops.glue).elements.isEmpty)
        #expect(drops.dropped == [7])
        #expect(try Vec<Int32>.fromElem(7, 3, Recorded.self, .unknown, drops.glue).elements == [-7, -7, 7])
        #expect(drops.dropped == [7])
        #expect(clones == [7, 7])
    }

    @Test(.stdLocations) func aRepeatedValueIsClonedThenMovedInLast() throws {
        clones = []
        #expect(try Vec<Int32>.fromElem(7, 3, Recorded.self, .unknown).elements == [-7, -7, 7])
        #expect(clones == [7, 7])
        #expect(try Vec<Int32>.fromElem(7, 1, Recorded.self, .unknown).elements == [7])
        #expect(try Vec<Int32>.fromElem(7, 0, Recorded.self, .unknown).elements.isEmpty)
        #expect(clones == [7, 7])
    }

    @Test(.stdLocations) func aJoinClonesEachPartThenTheSeparatorBeforeTheNext() throws {
        clones = []
        let vectors: ArraySlice<Vec<Int32>> = [Vec(elements: [1, 2]), Vec(elements: [3])]
        #expect(try Slices<Vec<Int32>>.join(vectors, 9, Recorded.self, .unknown).elements == [-1, -2, -9, -3])
        #expect(clones == [1, 2, 9, 3])
        clones = []
        #expect(
            try Slices<Vec<Int32>>.joinBorrowed(
                vectors, 9, Vec<Int32>.AsSlice.self, Recorded.self, .unknown
            ).elements == [-1, -2, -9, -3])
        #expect(clones == [1, 2, 9, 3])
        clones = []
        let slices: ArraySlice<ArraySlice<Int32>> = [[1], [], [2]]
        let separator: ArraySlice<Int32> = [8, 9]
        let joined = try Slices<ArraySlice<Int32>>.joinSlice(slices, separator, Recorded.self, .unknown)
        #expect(joined.elements == [-1, -8, -9, -8, -9, -2])
        #expect(clones == [1, 8, 9, 8, 9, 2])
        clones = []
        let arrays: ArraySlice<[Int32]> = [[1, 2], [3]]
        #expect(
            try Slices<[Int32]>.joinSlice(arrays, separator, Recorded.self, .unknown).elements
                == [-1, -2, -8, -9, -3])
        #expect(clones == [1, 2, 8, 9, 3])
        clones = []
        let drops = ElementDrops()
        let failed = panicked {
            () throws(Panic) in
            try Slices<[Int32]>.join(arrays, 9, RecordedTwice.self, .unknown, drops.glue)
        }
        #expect(failed == "third clone")
        #expect(drops.dropped == [-1, -2])
        let empty = ArraySlice<Vec<Int32>>()
        #expect(try Slices<Vec<Int32>>.join(empty, 9, Recorded.self, .unknown).elements.isEmpty)
        #expect(clones == [1, 2])
    }
}

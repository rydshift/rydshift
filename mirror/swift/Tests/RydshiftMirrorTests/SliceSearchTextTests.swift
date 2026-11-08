import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func aBinarySearchFindsTheEqualElementRustsDoes() throws {
    let values: ArraySlice<Int32> = [1, 2, 3, 3, 3, 3, 3, 8, 9]
    #expect(try Slices<Int32>.binarySearch(values, 3, Integer<Int32>.Ord.self) == .ok(6))
    #expect(try Slices<Int32>.binarySearch(values, 4, Integer<Int32>.Ord.self) == .err(7))
    #expect(try Slices<Int32>.binarySearch(values, 0, Integer<Int32>.Ord.self) == .err(0))
    #expect(try Slices<Int32>.binarySearch(values, 10, Integer<Int32>.Ord.self) == .err(9))
    #expect(try Slices<Int32>.binarySearch([], 1, Integer<Int32>.Ord.self) == .err(0))
    var probed: [Int32] = []
    let found = try Slices<Int32>.binarySearchBy(values[2...]) { (element: Int32) throws(Panic) in
        probed.append(element)
        return Ordering.of(element, 8)
    }
    #expect(found == .ok(5))
    #expect(probed == [3, 8, 9, 8])
    let keyed = try Slices<(Int32, Int32)>.binarySearchByKey(
        [(0, 1), (0, 4), (0, 9)][...], 5, { (pair: (Int32, Int32)) throws(Panic) in pair.1 },
        Integer<Int32>.Ord.self)
    #expect(keyed == .err(2))
    var dropped: [Int32] = []
    let dropping = try Slices<Int32>.binarySearchByKey(
        [1, 3, 5, 7, 9][...], 6, { (value: Int32) throws(Panic) in value },
        Integer<Int32>.Ord.self, { (key: Int32) throws(Panic) in dropped.append(key) })
    #expect(dropping == .err(3))
    #expect(dropped == [5, 7, 7, 5])
}

@Test(.stdLocations) func aMutableSliceSplitsAtEitherEnd() throws {
    let vector = Vec(elements: [Int32(1), 2, 3])
    let slice = MutSlice(vector: vector)
    guard let split = slice.splitFirstMut() else {
        Issue.record("no first element")
        return
    }
    let (first, rest) = split
    first.value = 10
    #expect(Swift.Array(rest.shared) == [2, 3])
    guard let ending = slice.splitLastMut() else {
        Issue.record("no last element")
        return
    }
    let (last, before) = ending
    last.value = 30
    #expect(Swift.Array(before.shared) == [10, 2])
    #expect(vector.elements == [10, 2, 30])
    #expect(MutSlice(vector: Vec<Int32>()).splitFirstMut() == nil)
}

/// A value that says when it is dropped, and whose clone panics once `failing` clones are made.
struct Noted {
    let name: Swift.String
}

nonisolated(unsafe) var notes: [Swift.String] = []
nonisolated(unsafe) var clonesLeft = Swift.Int.max

enum NotedClone: CloneWitness {
    typealias Value = Noted

    static func clone(_ value: Noted, at location: Location) throws(Panic) -> Noted {
        if clonesLeft == 0 { try Panics.raise("clone", at: testPanicLocation) }
        clonesLeft -= 1
        return Noted(name: value.name + "'")
    }
}

func noteDrop(_ value: Noted) throws(Panic) {
    notes.append(value.name)
}

@Suite(.serialized) struct Resizes {
    @Test(.stdLocations) func shrinkingDropsTheTailThenTheValue() throws {
        notes = []
        clonesLeft = .max
        let vector = Vec(elements: [Noted(name: "a"), Noted(name: "b"), Noted(name: "c")])
        try vector.resize(1, Noted(name: "v"), NotedClone.self, noteDrop)
        #expect(vector.elements.map(\.name) == ["a"])
        #expect(notes == ["b", "c", "v"])
    }

    @Test(.stdLocations) func growingClonesThenMovesTheValueIn() throws {
        notes = []
        clonesLeft = .max
        let vector = Vec(elements: [Noted(name: "a")])
        try vector.resize(4, Noted(name: "v"), NotedClone.self, noteDrop)
        #expect(vector.elements.map(\.name) == ["a", "v'", "v'", "v"])
        #expect(notes.isEmpty)
    }

    @Test(.stdLocations) func aPanickingCloneLeavesTheClonesAndDropsTheValue() throws {
        notes = []
        clonesLeft = 1
        let vector = Vec(elements: [Noted(name: "a")])
        let message = panicMessage { () throws(Panic) in
            try vector.resize(4, Noted(name: "v"), NotedClone.self, noteDrop)
        }
        #expect(message == "clone")
        #expect(vector.elements.map(\.name) == ["a", "v'"])
        #expect(notes == ["v"])
    }
}

@Test(.stdLocations) func bytesAreTextWhereRustReadsThemAsUtf8() throws {
    func checked(_ bytes: [UInt8]) -> Utf8Error? {
        guard case .err(let error) = Str.fromUtf8(bytes[...]) else { return nil }
        return error
    }
    #expect(checked([0xEF, 0xBB, 0xBF, 0x61]) == nil)
    #expect(checked([0xF0, 0x9F, 0x98, 0x80]) == nil)
    #expect(checked([0x61, 0x80]) == Utf8Error(upTo: 1, length: 1))
    #expect(checked([0x61, 0xC3]) == Utf8Error(upTo: 1, length: nil))
    #expect(checked([0xE2, 0x82]) == Utf8Error(upTo: 0, length: nil))
    #expect(checked([0xE2, 0x41]) == Utf8Error(upTo: 0, length: 1))
    #expect(checked([0xE2, 0x82, 0x41]) == Utf8Error(upTo: 0, length: 2))
    #expect(checked([0xED, 0xA0, 0x80]) == Utf8Error(upTo: 0, length: 1))
    #expect(checked([0xF4, 0x90, 0x80, 0x80]) == Utf8Error(upTo: 0, length: 1))
    #expect(checked([0xC0, 0xAF]) == Utf8Error(upTo: 0, length: 1))
    #expect(plain(Str.fromUtf8Unchecked(ArraySlice<UInt8>([0x72, 0xC3, 0xA9]))) == "ré")
    let error = Utf8Error(upTo: 2, length: 1)
    #expect(try displayed(error, Utf8Error.Display.self) == "invalid utf-8 sequence of 1 bytes from index 2")
    #expect(try displayed(Utf8Error(upTo: 1, length: nil), Utf8Error.Display.self)
        == "incomplete utf-8 byte sequence from index 1")
    #expect(try debugged(error, Utf8Error.Debug.self) == "Utf8Error { valid_up_to: 2, error_len: Some(1) }")
}

@Test(.stdLocations) func aStringOfBytesThatAreNotUtf8GivesThemBack() throws {
    guard case .err(let error) = RustString.fromUtf8(Vec(elements: [0x6F, 0x6B, 0xFF, 0x21])) else {
        Issue.record("bytes that are not UTF-8 made a string")
        return
    }
    #expect(try displayed(error, FromUtf8Error.Display.self) == "invalid utf-8 sequence of 1 bytes from index 2")
    #expect(
        try debugged(error, FromUtf8Error.Debug.self)
            == "FromUtf8Error { bytes: [111, 107, 255, 33], error: Utf8Error { valid_up_to: 2, error_len: Some(1) } }")
    #expect(error.intoBytes().elements == [0x6F, 0x6B, 0xFF, 0x21])
    guard case .ok(let text) = RustString.fromUtf8(Vec(elements: [0x68, 0x69])) else {
        Issue.record("UTF-8 made no string")
        return
    }
    #expect(text.bytes == [0x68, 0x69])
    let unchecked = RustString.fromUtf8Unchecked(
        Vec(elements: [0x63, 0x61, 0x66, 0xC3, 0xA9], growth: .bytes, cap: 9)
    )
    #expect(unchecked.bytes == [0x63, 0x61, 0x66, 0xC3, 0xA9])
    #expect(unchecked.cap == 9)
}

@Test(.stdLocations) func boolsAndArraysAreOrderedAsRustOrdersThem() throws {
    #expect(try Boolean.Ord.cmp(false, true) == .Less)
    #expect(try Boolean.Ord.max(true, false) == true)
    #expect(try Boolean.PartialOrd.chainingLess(true, true) == nil)
    typealias Wide = Arrays<UInt64>
    #expect(try Wide.Ord<Integer<UInt64>.Ord>.cmp([1, 2], [1, 3]) == .Less)
    #expect(try Wide.PartialOrd<Integer<UInt64>.PartialOrd>.ge([2, 0], [1, 9], at: testPanicLocation))
}

@Test(.stdLocations) func discriminantsAndPollsAreWrittenAsTheirDerivesWriteThem() throws {
    #expect(try debugged(Discriminant(Swift.Int(2)), Discriminant.Debug.self) == "Discriminant(2)")
    #expect(try Discriminant.PartialEq.eq(Discriminant(1), Discriminant(1), at: testPanicLocation))
    typealias Polled = Poll<Int32>
    #expect(try debugged(.ready(3), Polled.Debug<Integer<Int32>.Debug>.self) == "Ready(3)")
    #expect(try debugged(.pending, Polled.Debug<Integer<Int32>.Debug>.self) == "Pending")
    #expect(try Polled.PartialOrd<Integer<Int32>.PartialOrd>.lt(.ready(1), .pending, at: testPanicLocation))
    #expect(try Polled.Ord<Integer<Int32>.Ord>.cmp(.ready(3), .ready(1)) == .Greater)
    #expect(try Polled.PartialEq<Integer<Int32>.PartialEq>.eq(.ready(2), .ready(2), at: testPanicLocation))
}

@Test(.stdLocations) func runsOfASliceAndIndicesOfTextAreClonedWhereTheyAre() throws {
    let windows = Windows([Int32(1), 2, 3][...], 2)
    _ = try windows.next()
    let copy = try Windows<Int32>.Clone.clone(windows, at: testPanicLocation)
    let whole = { (window: ArraySlice<Int32>) in Swift.Array(window) }
    #expect(try copy.next().map(whole) == [2, 3])
    #expect(try windows.next().map(whole) == [2, 3])
    let indices = CharIndices(Str("héllo"))
    _ = try indices.next()
    _ = try indices.next()
    let cloned = try CharIndices.Clone.clone(indices, at: testPanicLocation)
    #expect(try cloned.next()?.0 == 3)
}

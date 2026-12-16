import Testing

@testable import RydshiftMirror

/// A place of `value`, written back where it is changed.
private func placeOf<Value>(_ value: Value) -> (MutRef<Value>, () -> Value) {
    var held = value
    return (MutRef(get: { held }, set: { (written: Value) in held = written }), { held })
}

@Test(.stdLocations) func textIsClonedIntoAStringThatKeepsItsRoom() throws {
    let string = try RustString.withCapacity(32)
    try string.pushStr(Str("before"))
    let room = string.capacity
    try Str.ToOwned.cloneInto(Str("after"), MutRef.of(string), nil)
    #expect(string.str == Str("after"))
    #expect(string.capacity == room)
}

@Test(.stdLocations) func aSliceIsClonedIntoAVectorCutToItsLengthAndGrownPastIt() throws {
    let longer = Vec(elements: [Int32(9), 9, 9, 9])
    try IntsOwned.cloneInto([1, 2][...], MutRef.of(longer), nil)
    #expect(longer.elements == [1, 2])
    let shorter = Vec(elements: [Int32(9)])
    try IntsOwned.cloneInto([3, 4, 5][...], MutRef.of(shorter), nil)
    #expect(shorter.elements == [3, 4, 5])
}

@Test(.stdLocations) func whatAVectorIsCutToDropsAsTruncatingDropsIt() throws {
    let vector = Vec(elements: [Int32(1), 2, 3])
    var dropped: [[Int32]] = []
    try IntsOwned.cloneInto([7][...], MutRef.of(vector)) { (removed: Vec<Int32>) throws(Panic) in
        dropped.append(removed.elements)
    }
    #expect(vector.elements == [7])
    #expect(dropped == [[2, 3]])
}

@Test(.stdLocations) func aValueIsClonedIntoItsPlaceByCloneFrom() throws {
    let (place, read) = placeOf(Int32(1))
    try OwnedClone<Integer<Int32>.Clone>.cloneInto(5, place, nil)
    #expect(read() == 5)
}

/// `ToOwned` of an impl without its own `clone_into`, which makes a value and drops the one it
/// writes over.
private enum Doubled: ToOwnedWitness {
    static func toOwned(_ value: Int32) throws(Panic) -> Int64 { Int64(value) * 2 }
    static func borrow(_ owned: Int64) throws(Panic) -> Int32 { Int32(truncatingIfNeeded: owned / 2) }
}

@Test(.stdLocations) func theProvidedCloneIntoWritesWhatToOwnedMakesAndDropsWhatWasThere() throws {
    let (place, read) = placeOf(Int64(8))
    var dropped: [Int64] = []
    try Doubled.cloneInto(3, place) { (old: Int64) throws(Panic) in dropped.append(old) }
    #expect(read() == 6)
    #expect(dropped == [8])
}

nonisolated(unsafe) private var vectorCloneLog: [String] = []

/// `Clone` of numbers with a `clone_from` of its own, which notes each call.
private enum NotedNumberClone: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        vectorCloneLog.append("clone \(value)")
        return value
    }

    static func cloneFrom(_ value: inout Int32, _ source: Int32, at location: Location) throws(Panic) {
        vectorCloneLog.append("clone_from \(source) over \(value)")
        value = source
    }
}

private enum NotedGlue: DropGlue {
    typealias Value = Int32

    static func drop(_ value: Int32) throws(Panic) { vectorCloneLog.append("drop \(value)") }
}

@Test(.stdLocations) func aVectorClonesFromItsSourceAsCloneIntoOfItsElements() throws {
    vectorCloneLog = []
    var longer = Vec(elements: [Int32(1), 2, 3])
    try Vec<Int32>.CloneDropping<NotedNumberClone, NotedGlue>.cloneFrom(&longer, Vec(elements: [7]), at: testPanicLocation)
    #expect(longer.elements == [7])
    var shorter = Vec(elements: [Int32(4)])
    try Vec<Int32>.Clone<NotedNumberClone>.cloneFrom(&shorter, Vec(elements: [8, 9]), at: testPanicLocation)
    #expect(shorter.elements == [8, 9])
    #expect(vectorCloneLog == ["drop 2", "drop 3", "clone_from 7 over 1", "clone_from 8 over 4", "clone 9"])
}

@Test(.stdLocations) func aVectorOfCopiesClonesFromItsSourceWithoutCloning() throws {
    vectorCloneLog = []
    var copies = Vec(elements: [Int32(1), 2])
    try Vec<Int32>.CloneCopies<NotedNumberClone>.cloneFrom(&copies, Vec(elements: [5, 6, 7]), at: testPanicLocation)
    #expect(copies.elements == [5, 6, 7])
    #expect(vectorCloneLog.isEmpty)
}

private enum NotedOptionGlue: DropGlue {
    typealias Value = Int32?

    static func drop(_ value: Int32?) throws(Panic) {
        if let held = value { vectorCloneLog.append("drop \(held)") }
    }
}

@Test(.stdLocations) func anOptionClonesItsPayloadFromTheSourcesOrReplacesAndDropsIt() throws {
    vectorCloneLog = []
    typealias Cloning = CloneFromDropping<Option<Int32>.Clone<NotedNumberClone>, NotedOptionGlue>
    var both: Int32? = 1
    try Cloning.cloneFrom(&both, 2, at: testPanicLocation)
    #expect(both == 2)
    var emptied: Int32? = 3
    try Cloning.cloneFrom(&emptied, nil, at: testPanicLocation)
    #expect(emptied == nil)
    var filled: Int32? = nil
    try Cloning.cloneFrom(&filled, 4, at: testPanicLocation)
    #expect(filled == 4)
    #expect(vectorCloneLog == ["clone_from 2 over 1", "drop 3", "clone 4"])
}

@Test(.stdLocations) func aResultClonesFromTheSourcesPayloadOfItsVariant() throws {
    vectorCloneLog = []
    typealias Cloning = RustResult<Int32, Int32>.Clone<NotedNumberClone, NotedNumberClone>
    var ok: RustResult<Int32, Int32> = .ok(1)
    try Cloning.cloneFrom(&ok, .ok(2), at: testPanicLocation)
    var err: RustResult<Int32, Int32> = .err(3)
    try Cloning.cloneFrom(&err, .err(4), at: testPanicLocation)
    var switched: RustResult<Int32, Int32> = .ok(5)
    try Cloning.cloneFrom(&switched, .err(6), at: testPanicLocation)
    #expect(vectorCloneLog == ["clone_from 2 over 1", "clone_from 4 over 3", "clone 6"])
}

@Test(.stdLocations) func aReverseAndABoxCloneWhatTheyHoldFromTheSources() throws {
    vectorCloneLog = []
    var reverse = Reverse(Int32(1))
    try Reverse<Int32>.Clone<NotedNumberClone>.cloneFrom(&reverse, Reverse(2), at: testPanicLocation)
    var boxed = Box(Int32(3))
    try Box<Int32>.Clone<NotedNumberClone>.cloneFrom(&boxed, Box(4), at: testPanicLocation)
    #expect(reverse._0 == 2)
    #expect(boxed.value == 4)
    #expect(vectorCloneLog == ["clone_from 2 over 1", "clone_from 4 over 3"])
}

@Test(.stdLocations) func aStringClonedFromKeepsItsRoom() throws {
    var string = try RustString.withCapacity(64)
    try string.pushStr(Str("before"))
    try RustString.Clone.cloneFrom(&string, RustString(bytes: Array("after".utf8)), at: testPanicLocation)
    #expect(string.str == Str("after"))
    #expect(string.capacity == 64)
}

@Test(.stdLocations) func anArrayClonesEachElementFromTheSourcesAndOneOfCopiesCopies() throws {
    vectorCloneLog = []
    var elements: [Int32] = [1, 2]
    try Arrays<Int32>.Clone<NotedNumberClone>.cloneFrom(&elements, [3, 4], at: testPanicLocation)
    var copies: [Int32] = [5]
    try Arrays<Int32>.CloneCopies<NotedNumberClone>.cloneFrom(&copies, [6], at: testPanicLocation)
    #expect(try Arrays<Int32>.CloneCopies<NotedNumberClone>.clone([7], at: testPanicLocation) == [7])
    #expect(elements == [3, 4])
    #expect(copies == [6])
    #expect(vectorCloneLog == ["clone_from 3 over 1", "clone_from 4 over 2"])
}

/// `Clone` of numbers whose `clone_from` is the provided one.
private enum PlainClone: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        vectorCloneLog.append("clone \(value)")
        return value
    }
}

@Test(.stdLocations) func aValueWithGlueReplacedByItsCloneIsDroppedAfterIt() throws {
    vectorCloneLog = []
    var value: Int32 = 1
    try CloneReplacing<PlainClone, NotedGlue>.cloneFrom(&value, 2, at: testPanicLocation)
    try CloneProvided<NotedNumberClone>.cloneFrom(&value, 3, at: testPanicLocation)
    #expect(value == 3)
    #expect(vectorCloneLog == ["clone 2", "drop 1", "clone 3"])
}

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

@Test func aRepeatedValueIsClonedThenMovedInLast() throws {
    clones = []
    #expect(try Vec<Int32>.fromElem(7, 3, Recorded.self).elements == [-7, -7, 7])
    #expect(clones == [7, 7])
    #expect(try Vec<Int32>.fromElem(7, 1, Recorded.self).elements == [7])
    #expect(try Vec<Int32>.fromElem(7, 0, Recorded.self).elements.isEmpty)
    #expect(clones == [7, 7])
}

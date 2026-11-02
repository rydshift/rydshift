import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func aStepOfZeroDropsTheIteratorItIsHanded() throws {
    var dropped: [Int32] = []
    let source = Elements<Int32>([1, 2, 3], .sequential).dropping { (item: Int32) throws(Panic) in
        dropped.append(item)
    }
    #expect(try source.next() == 1)
    #expect(panicked { () throws(Panic) in try source.stepBy(0) } == "assertion failed: step != 0")
    #expect(dropped == [2, 3])
}

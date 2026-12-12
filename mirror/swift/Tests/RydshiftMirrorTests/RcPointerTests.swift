import Testing

@testable import RydshiftMirror

// A pointer `into_raw` gave keeps what tells the allocation it was given of, which `from_raw` takes
// back with the count as it was.

private final class Node {
    let name: String
    init(_ name: String) { self.name = name }
}

@Test(.stdLocations) func aReferenceIsTakenBackOfAPointerToAValue() {
    let shared = Rc(Int32(7))
    shared.allocation.retainStrong()
    let pointer = shared.intoRaw()
    let back = Rc<Int32>.fromRaw(pointer)
    #expect(Rc.ptrEq(shared, back))
    #expect(Rc.strongCount(back) == 2)
}

@Test(.stdLocations) func aReferenceIsTakenBackOfAPointerToAnObject() {
    let shared = Rc(Node("node"))
    let pointer = shared.intoRawObject()
    #expect(pointer === shared.value)
    let back = Rc<Node>.fromRawObject(pointer)
    #expect(Rc.ptrEq(shared, back))
    #expect(Rc.strongCount(back) == 1)
}

@Test(.stdLocations) func eachPointerOfOneAllocationIsTakenBackOnce() {
    let shared = Rc(Node("node"))
    shared.allocation.retainStrong()
    let first = shared.intoRawObject()
    let second = shared.intoRawObject()
    #expect(Rc.ptrEq(Rc<Node>.fromRawObject(first), shared))
    #expect(Rc.ptrEq(Rc<Node>.fromRawObject(second), shared))
}

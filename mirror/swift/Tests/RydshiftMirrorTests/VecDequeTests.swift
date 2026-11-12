import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func aDequeIsPushedAndPoppedAtBothEnds() throws {
    let deque = VecDeque<Int8>(growth: VecGrowth(size: 1, align: 1))
    try deque.pushBack(1)
    #expect(deque.capacity == 8)
    try deque.pushFront(0)
    for value in Int8(2)..<9 { try deque.pushBack(value) }
    #expect(deque.capacity == 16)
    try deque.pushFront(-1)
    #expect(deque.elements == [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8])
    #expect(deque.popFront() == -1)
    #expect(deque.popBack() == 8)
    #expect(deque.front() == 0)
    #expect(deque.back() == 7)
    #expect(try deque.index(3, at: testPanicLocation) == 3)
    #expect(panicked { () throws(Panic) in _ = try deque.index(20, at: testPanicLocation) } == "out of bounds access")
}

@Test(.stdLocations) func aDequeRetainsAndRotatesAsRusts() throws {
    let deque = VecDeque<Int8>(elements: [1, 2, 3, 4, 5, 6], head: 0, growth: VecGrowth(size: 1, align: 1), cap: 6)
    var asked: [Int8] = []
    try deque.retain { (value: Int8) throws(Panic) in
        asked.append(value)
        return value % 2 == 0
    }
    #expect(asked == [1, 2, 3, 4, 5, 6])
    #expect(deque.elements == [2, 4, 6])
    try deque.rotateLeft(1)
    #expect(deque.elements == [4, 6, 2])
    try deque.rotateRight(1)
    #expect(deque.elements == [2, 4, 6])
    #expect(panicked { () throws(Panic) in try deque.rotateLeft(4) } == "assertion failed: n <= self.len()")
    let split = try deque.splitOff(1)
    #expect(deque.elements == [2])
    #expect(split.elements == [4, 6])
    #expect(panicked { () throws(Panic) in _ = try deque.splitOff(2) } == "`at` out of bounds")
    #expect(try deque.contains(2, Primitive<Int8>.self))
}

@Test func makingADequeContiguousLendsItsElements() throws {
    let deque = try VecDeque<Int8>.withCapacity(8, VecGrowth(size: 1, align: 1))
    for value in Int8(1)...3 { try deque.pushBack(value) }
    try deque.pushFront(0)
    let contiguous = deque.makeContiguous()
    contiguous[1] = 9
    contiguous[3] = 7
    #expect(deque.elements == [0, 9, 2, 7])
    #expect(deque.head == 0)
    #expect(deque.capacity == 8)
}

@Test(.stdLocations) func aDequeHashesEachElementAfterItsLength() throws {
    let deque = VecDeque<UInt8>(elements: [1, 2], head: 0, growth: VecGrowth(size: 1, align: 1), cap: 2)
    #expect(try recorded(deque, VecDeque<UInt8>.Hash<Integer<UInt8>.Hash>.self)
        == ["[2, 0, 0, 0, 0, 0, 0, 0]", "[1]", "[2]"])
}

@Test(.stdLocations) func aDequeOrdersItsElementsFrontToBack() throws {
    let left = VecDeque<Int32>(elements: [1, 2], head: 0, growth: VecGrowth(size: 4, align: 4), cap: 2)
    let right = VecDeque<Int32>(elements: [1, 3], head: 0, growth: VecGrowth(size: 4, align: 4), cap: 2)
    typealias Partial = VecDeque<Int32>.PartialOrd<Integer<Int32>.PartialOrd>
    typealias Total = VecDeque<Int32>.Ord<Integer<Int32>.Ord>
    #expect(try Partial.partialCmp(left, right, at: testPanicLocation) == .Less)
    #expect(try Total.cmp(right, left) == .Greater)
}

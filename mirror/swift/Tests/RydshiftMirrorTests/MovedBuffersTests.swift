import Testing

@testable import RydshiftMirror

// A buffer that changes hands lies where it did.

private let word = ElementRow(4, 4)
private let growth = VecGrowth(size: 4, align: 4)

private func vector(_ elements: [UInt32]) -> Vec<UInt32> { Vec(elements: elements, growth: growth) }
private func lies(_ vector: Vec<UInt32>) -> UInt { vector.elementPlace(0, word).address }
private func front(_ deque: VecDeque<UInt32>) -> UInt { deque.slotPlace(deque.slot(0), word).address }
private func lies(_ boxed: Box<ArraySlice<UInt32>>) -> UInt { boxed.lying.address }

@Test(.stdLocations) func vectorsThatChangePlacesTakeTheirBuffersWithThem() {
    let (near, far) = (vector([1]), vector([2, 3]))
    let (nearAt, farAt) = (lies(near), lies(far))
    near.swap(with: far)
    #expect((lies(near), lies(far)) == (farAt, nearAt))
    let old = near.replace(with: far)
    #expect((lies(near), lies(old)) == (nearAt, farAt))
    #expect((near.elements, old.elements) == ([1], [2, 3]))
}

@Test(.stdLocations) func aViewOfAVectorLiesWhereItDoes() {
    let source = vector([1, 2])
    let view = source.placed({ Int32($0) }, { UInt32($0) })
    let at = view.elementPlace(0, word).address
    #expect(lies(source) == at)
    let crossed = source.crossed { (held: UInt32) in Int32(held) }
    #expect(crossed.elementPlace(0, word).address == at)
}

@Test(.stdLocations) func aDequeKeepsTheBufferOfItsVector() throws {
    let made = vector([1, 2, 3])
    let at = lies(made)
    let deque = try VecDeque.gathered(made.intoIter(.positional), growth)
    #expect(front(deque) == at)
    let other = try VecDeque.gathered(vector([4]).intoIter(.positional), growth)
    let otherAt = front(other)
    deque.swap(with: other)
    #expect((front(deque), front(other)) == (otherAt, at))
    #expect(front(try VecDeque.gathered(other.intoIter(), growth)) == at)
    #expect(lies(deque.intoVec()) == otherAt)
}

@Test(.stdLocations) func aBoxedSliceLiesInItsVectorsBuffer() throws {
    let made = vector([1, 2, 3])
    let at = lies(made)
    let boxed = made.boxedSlice
    #expect(lies(boxed) == at)
    let back = Vec(boxed: boxed, growth: growth)
    #expect(lies(back) == at)
    try back.push(4)
    #expect(lies(back) != at)
    let array = Box<[UInt32]>([5, 6])
    let arrayAt = array.lying.address
    #expect(lies(Box<ArraySlice<UInt32>>(array.value[...], unsizing: array)) == arrayAt)
}

@Test(.stdLocations) func whatIntoIterGivesIsCollectedInItsBuffer() throws {
    let made = vector([1, 2, 3, 4])
    let at = lies(made)
    let given = made.intoIter(.positional)
    _ = try given.next()
    let rest = try given.collectVec(growth)
    #expect(rest.elements == [2, 3, 4])
    #expect(lies(rest) == at)
    #expect(lies(try rest.intoIter(.positional).map { (held: UInt32) in held + 1 }.collectVec(growth)) == at)
}

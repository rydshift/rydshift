import Testing

@testable import RydshiftMirror

/// `[3, 1, 4, 1, 5]` rebuilt as Rust's `From<Vec<T>>` rebuilds it: `[5, 3, 4, 1, 1]`.
private func heap() throws(Panic) -> BinaryHeap<Int32> {
    try BinaryHeap<Int32>.from(Elements([3, 1, 4, 1, 5], .sequential), Ordered<Int32>.self, VecGrowth(size: 4, align: 4))
}

@Test(.stdLocations) func aGuardOnlyReadLeavesTheHeapAsItWas() throws {
    let heap = try heap()
    let guarded = try #require(heap.peekMut())
    #expect(guarded.value == 5)
    try guarded.drop()
    #expect(heap.values == [5, 3, 4, 1, 1])
}

@Test(.stdLocations) func aGuardLentMutablySetsTheRestAsideAndSiftsAsItDrops() throws {
    let heap = try heap()
    let guarded = try #require(heap.peekMut())
    guarded.place().value = 0
    #expect(heap.len == 1)
    try guarded.drop()
    #expect(heap.values == [4, 3, 0, 1, 1])
}

@Test(.stdLocations) func aRefreshSaysWhetherAnotherTookTheGreatestsPlace() throws {
    let heap = try heap()
    let guarded = try #require(heap.peekMut())
    #expect(try guarded.refresh() == false)
    guarded.place().value = 0
    #expect(try guarded.refresh() == true)
    #expect(guarded.value == 4)
    guarded.place().value = 9
    #expect(try guarded.refresh() == false)
    try guarded.drop()
    #expect(heap.values == [9, 3, 0, 1, 1])
}

@Test(.stdLocations) func aPopTakesOutTheGreatestAsItWasWritten() throws {
    let heap = try heap()
    let guarded = try #require(heap.peekMut())
    guarded.place().value = 0
    #expect(try guarded.pop() == 0)
    try guarded.drop()
    #expect(heap.len == 4)
}

@Test(.stdLocations) func aGuardNeverDroppedLeavesTheGreatestAlone() throws {
    let heap = try heap()
    let guarded = try #require(heap.peekMut())
    guarded.place().value = 2
    #expect(heap.values == [2])
}

@Test func anEmptyHeapHasNoGuard() {
    #expect(BinaryHeap<Int32>.new(Ordered<Int32>.self, VecGrowth(size: 4, align: 4)).peekMut() == nil)
}

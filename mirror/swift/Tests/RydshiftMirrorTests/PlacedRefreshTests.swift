import Testing

@testable import RydshiftMirror

// A source changed by another path than a view of it, as through another view or what a callee
// gave back of it, makes each live view hold its values again; a list and a heap are views too.

private func widened(_ value: Int32) -> Int64 { Int64(value) }
private func narrowed(_ value: Int64) -> Int32 { Int32(truncatingIfNeeded: value) }

@Test(.stdLocations) func aViewHoldsWhatItsSourceHoldsAfterAChangeByAnotherPath() throws {
    let source = Vec<Int32>(elements: [1])
    let view = source.placed(widened, narrowed)
    let other = source.placed(widened, narrowed)
    try source.push(2)
    #expect(view.elements == [1, 2])
    try other.push(3)
    #expect(view.elements == [1, 2, 3])
    // A view of a view holds what the source holds too.
    let nested = view.placed({ (value: Int64) in value * 10 }, { (value: Int64) in value / 10 })
    try source.push(4)
    #expect(nested.elements == [10, 20, 30, 40])
    let box = Box<Int32>(5)
    let boxView = box.placed(widened, narrowed)
    box.value = 6
    #expect(boxView.value == 6)
    let deque = VecDeque<Int32>(growth: .unknown)
    let dequeView = deque.placed(widened, narrowed)
    try deque.pushBack(7)
    #expect(dequeView.elements == [7])
}

@Test(.stdLocations) func mapViewsHoldWhatTheirSourcesHoldAfterAChangeByAnotherPath() throws {
    let source: HashMap<UInt32, Int32, Seen> = try seenMap(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, size: 8)
    let view = source.placed(widened, narrowed)
    _ = try source.insert(1, 10)
    #expect(try view.get(1) == 10)
    let tree = BTreeMap<Int32, Int32>.new(Ordered<Int32>.self)
    let treeView = tree.placed(widened, narrowed)
    let other = tree.placed(widened, narrowed)
    // A place a view lent ends before another path changes the map, as Rust's borrow does.
    let place = try treeView.entry(1).orInsert(1)
    place.value = 11
    #expect(try tree.get(1) == 11)
    #expect(try other.get(1) == 11)
    _ = try other.insert(2, 2)
    #expect(try treeView.get(2) == 2)
    #expect(try treeView.get(1) == 11)
}

@Test func aPlacedListMakesEachOfItsChangesTheSourcesKeepingWhatItLent() throws {
    let source = LinkedList<Int32>()
    source.pushBack(1)
    let view = source.placed(widened, narrowed)
    view.pushBack(2)
    view.pushFront(0)
    #expect(source.elements == [0, 1, 2])
    let front = view.frontMut()
    front?.value = 5
    front?.value = 6
    #expect(source.elements == [6, 1, 2])
    source.pushBack(3)
    #expect(view.elements == [6, 1, 2, 3])
    #expect(view.crossed(narrowed) === source)
}

@Test(.stdLocations) func aPlacedHeapIsAHeapOfAViewOfItsVector() throws {
    let source = BinaryHeap<Int32>.new(Ordered<Int32>.self, .unknown)
    try source.push(3)
    let view = source.placed(widened, narrowed)
    try view.push(9)
    try view.push(1)
    #expect(source.values.sorted() == [1, 3, 9])
    #expect(source.values.first == 9)
    #expect(view.crossed(narrowed, widened) === source)
}

@Test func aPlacedPollAndEndHoldWhatTheyHoldMade() {
    #expect(Poll<Int32>.ready(2).placed(widened).isReady)
    if case .Included(let value) = Bound<Int32>.Included(3).placed(widened) {
        #expect(value == 3)
    } else {
        Issue.record("an included end made again is no included end")
    }
}

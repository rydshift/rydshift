import Testing

@testable import RydshiftMirror

// The recasters, which make a value one side of a call holds one of the type the other side
// holds and back, and the recasting witnesses, which forward to a witness of the other side's
// type through them.

private struct Tile: Equatable {
    var mark: Int32
}

/// A vector of tiles held as one of `Any`, as generic code holds a vector of a value it erases.
private typealias Erased = VecRecaster<CastRecaster<Tile, Any>>

nonisolated(unsafe) private var tilesDropped = 0

private enum TilesGlue: DropGlue {
    static func drop(_ value: Vec<Tile>) throws(Panic) { tilesDropped += value.elements.count }
}

private enum TilesClone: CloneWitness {
    typealias Value = Vec<Tile>
    static func clone(_ value: Vec<Tile>, at location: Location) throws(Panic) -> Vec<Tile> {
        Vec(elements: value.elements.map { value in Tile(mark: value.mark + 1) })
    }
}

private enum TilesEq: PartialEqWitness {
    typealias Value = Vec<Tile>
    typealias Other = Vec<Tile>
    static var isEq: Swift.Bool { true }
    static func eq(_ value: Vec<Tile>, _ other: Vec<Tile>, at location: Location) throws(Panic) -> Swift.Bool {
        value.elements == other.elements
    }
}

private enum TilesCompared: PartialOrdWitness {
    typealias Value = Vec<Tile>
    typealias Other = Vec<Tile>
    static func partialCmp(
        _ value: Vec<Tile>, _ other: Vec<Tile>, at location: Location
    ) throws(Panic) -> Ordering? {
        Ordering.of(value.elements.count, other.elements.count)
    }
}

private enum TilesOrd: OrdWitness {
    typealias Value = Vec<Tile>
    typealias Comparing = TilesCompared
    static func cmp(_ value: Vec<Tile>, _ other: Vec<Tile>) throws(Panic) -> Ordering {
        Ordering.of(value.elements.count, other.elements.count)
    }
    static func maxDropping<Glue: DropGlue>(
        _ value: Vec<Tile>, _ other: Vec<Tile>, _ dropValue: Glue.Type
    ) throws(Panic) -> Vec<Tile> where Glue.Value == Vec<Tile> {
        let longer = value.elements.count < other.elements.count
        try dropValue.drop(longer ? value : other)
        return longer ? other : value
    }
    static func minDropping<Glue: DropGlue>(
        _ value: Vec<Tile>, _ other: Vec<Tile>, _ dropValue: Glue.Type
    ) throws(Panic) -> Vec<Tile> where Glue.Value == Vec<Tile> { value }
    static func clampDropping<Glue: DropGlue>(
        _ value: Vec<Tile>, _ low: Vec<Tile>, _ high: Vec<Tile>, _ dropValue: Glue.Type,
        at location: Location
    ) throws(Panic) -> Vec<Tile> where Glue.Value == Vec<Tile> { value }
}

private func marks(_ vector: Vec<Any>) -> [Int32] {
    vector.elements.map { value in (castOrAbort(value, Tile.self, "Tile")).mark }
}

private func erased(_ marks: [Int32]) -> Vec<Any> {
    Vec(elements: marks.map { value in Tile(mark: value) as Any })
}

@Test func aRecasterOfAVectorMakesEachElementAndBack() {
    let made = Erased.made(Vec(elements: [Tile(mark: 1), Tile(mark: 2)]))
    #expect(marks(made) == [1, 2])
    #expect(Erased.back(made).elements == [Tile(mark: 1), Tile(mark: 2)])
    #expect(InverseRecaster<Erased>.made(made).elements == [Tile(mark: 1), Tile(mark: 2)])
}

@Test func aRecasterOfATupleMakesEachPartByItsOwn() {
    typealias Pair = TupleRecaster<Erased, SameRecaster<UInt8>>
    let held: (Vec<Tile>, UInt8) = (Vec(elements: [Tile(mark: 3)]), 4)
    let made = Pair.made(held)
    #expect(marks(made.0) == [3])
    #expect(made.1 == 4)
    let back: (Vec<Tile>, UInt8) = Pair.back(made)
    #expect(back.0.elements == [Tile(mark: 3)])
}

@Test func aRecasterOfAResultMakesWhatItHoldsEitherWay() {
    typealias Made = ResultRecaster<Erased, CastRecaster<Int32, Any>>
    guard case .ok(let ok) = Made.made(.ok(Vec(elements: [Tile(mark: 5)]))) else {
        Issue.record("an ok made an error")
        return
    }
    #expect(marks(ok) == [5])
    guard case .err(let err) = Made.back(.err(Int32(6) as Any)) else {
        Issue.record("an error made an ok")
        return
    }
    #expect(err == 6)
}

@Test func aRecasterOfOptionalsArraysAndBoxesMakesWhatTheyHold() {
    #expect(OptionalRecaster<Erased>.back(nil) == nil)
    guard let made = OptionalRecaster<Erased>.made(Vec(elements: [Tile(mark: 7)])) else {
        Issue.record("an optional recaster made nothing")
        return
    }
    #expect(marks(made) == [7])
    #expect(ArrayRecaster<CastRecaster<Tile, Any>>.back([Tile(mark: 8) as Any]) == [Tile(mark: 8)])
    #expect(marks(BoxRecaster<Erased>.made(Box(Vec(elements: [Tile(mark: 9)]))).value) == [9])
}

@Test func aRecasterOfAPlaceReadsItMadeAndWritesItMadeBack() {
    var held = Vec(elements: [Tile(mark: 1)])
    let place = MutRefRecaster<Erased>.made(MutRef(get: { held }, set: { value in held = value }))
    #expect(marks(place.value) == [1])
    place.value = erased([2, 3])
    #expect(held.elements == [Tile(mark: 2), Tile(mark: 3)])
}

@Test func aRecastingCloneClonesThroughTheHandedWitness() throws {
    typealias Clone = RecastingClone<TilesClone, Erased>
    #expect(marks(try Clone.clone(erased([1, 2]), at: testPanicLocation)) == [2, 3])
    var target = erased([0])
    try Clone.cloneFrom(&target, erased([4]), at: testPanicLocation)
    #expect(marks(target) == [5])
}

@Test(.stdLocations) func aRecastingComparisonComparesThroughTheHandedWitness() throws {
    typealias Eq = RecastingPartialEq<TilesEq, Erased, Erased>
    #expect(Eq.isEq)
    #expect(try Eq.eq(erased([1]), erased([1]), at: testPanicLocation))
    #expect(try !Eq.ne(erased([1]), erased([1])))
    typealias Ord = RecastingOrd<TilesOrd, Erased>
    #expect(try Ord.cmp(erased([1]), erased([1, 2])) == .Less)
    #expect(try Ord.Comparing.lt(erased([1]), erased([1, 2]), at: testPanicLocation))
}

@Test func aRecastingWitnessHandsGlueOfItsTypeMadeBack() throws {
    tilesDropped = 0
    typealias Ord = RecastingOrd<TilesOrd, Erased>
    let longer = try Ord.maxDropping(
        erased([1]), erased([2, 3]), RecastGlueThrough<TilesGlue, Erased>.self)
    #expect(marks(longer) == [2, 3])
    #expect(tilesDropped == 1)
}

@Test func aLentPlaceKeepsWhatTheBodyChangesInPlaceHoweverItEnds() throws {
    var held = Vec(elements: [Tile(mark: 1)])
    let place = MutRef(get: { held }, set: { value in held = value })
    try place.lent(Erased.made, Erased.back) { (lent: MutRef<Vec<Any>>) throws(Panic) in
        try lent.value.push(Tile(mark: 2))
    }
    #expect(held.elements == [Tile(mark: 1), Tile(mark: 2)])
    #expect(throws: Panic.self) {
        try place.lent(Erased.made, Erased.back) { (lent: MutRef<Vec<Any>>) throws(Panic) in
            lent.value.elements.removeAll()
            throw Panic("cleared", at: testPanicLocation)
        }
    }
    #expect(held.elements.isEmpty)
}

@Test func aPlacedVectorMakesEachOfItsChangesTheSourcesInPlace() throws {
    let source = Vec(elements: [Tile(mark: 1)])
    let placed = Erased.placed(source)
    try placed.push(Tile(mark: 2))
    placed.elements[0] = Tile(mark: 3)
    #expect(source.elements == [Tile(mark: 3), Tile(mark: 2)])
    // Crossed back, the view is the vector it is a view of.
    #expect(Erased.back(placed) === source)
    #expect(InverseRecaster<Erased>.placed(placed) === source)
    #expect(throws: Panic.self) {
        placed.elements.removeAll()
        throw Panic("cleared", at: testPanicLocation)
    }
    #expect(source.elements.isEmpty)
}

@Test func aPlaceRecastReadsViewsOfTheObjectsItHolds() throws {
    var held = Vec(elements: [Tile(mark: 1)])
    let place = MutRef(get: { held }, set: { value in held = value })
    let recast = MutRefRecaster<Erased>.made(place)
    try recast.value.push(Tile(mark: 2))
    #expect(held.elements == [Tile(mark: 1), Tile(mark: 2)])
    recast.value = erased([4])
    #expect(held.elements == [Tile(mark: 4)])
}

@Test func aPlacedDequeAndBoxMakeEachOfTheirChangesTheSourcesInPlace() throws {
    let deque = VecDeque<Tile>(growth: .unknown)
    let placed = VecDequeRecaster<CastRecaster<Tile, Any>>.placed(deque)
    try placed.pushBack(Tile(mark: 1))
    try placed.pushBack(Tile(mark: 2))
    #expect(deque.elements == [Tile(mark: 1), Tile(mark: 2)])
    #expect(VecDequeRecaster<CastRecaster<Tile, Any>>.back(placed) === deque)
    let box = Box(Vec(elements: [Tile(mark: 5)]))
    let boxed = BoxRecaster<Erased>.placed(box)
    try boxed.value.push(Tile(mark: 6))
    #expect(box.value.elements == [Tile(mark: 5), Tile(mark: 6)])
    boxed.value = erased([7])
    #expect(box.value.elements == [Tile(mark: 7)])
}

@Test func aVectorPutInAPlacedVectorAndChangedAfterIsTheSourcesToo() throws {
    let rows = Vec(elements: [Vec(elements: [Tile(mark: 1)])])
    let placed = VecRecaster<Erased>.placed(rows)
    try placed.push(erased([2]))
    // What the view holds after the push is a view of what the source holds.
    try placed.elements[1].push(Tile(mark: 3))
    try placed.elements[0].push(Tile(mark: 4))
    #expect(rows.elements.map(\.elements) == [[Tile(mark: 1), Tile(mark: 4)], [Tile(mark: 2), Tile(mark: 3)]])
    #expect(Erased.back(placed.elements[1]) === rows.elements[1])
    let boxed = Box(Vec(elements: [Tile(mark: 5)]))
    let view = BoxRecaster<Erased>.placed(boxed)
    view.value = erased([6])
    try view.value.push(Tile(mark: 7))
    #expect(boxed.value.elements == [Tile(mark: 6), Tile(mark: 7)])
}

import Testing

@testable import RydshiftMirror

// What a range of a tree or a deque lends, what an operation on two sets lends and what
// `get_disjoint_mut` lends each lie where the collection's own getter says.

private typealias Number = UInt32
private typealias Total = Integer<Number>.Ord
private typealias Same = Primitive<Number>
private typealias Hashing = Integer<Number>.Hash

private var nodes: NodeRow { NodeRow(node: 112, key: 4, value: 4, keys: 8, values: 52) }

/// Where what `lent` refers to lies, 0 where there is none.
private func address(_ lent: MutRef<Number>?) -> Swift.UInt { RawPointers.Valued<Number>.address(lent) }

private func tree(_ values: some Sequence<Number>) throws -> BTreeSet<Number> {
    let set = BTreeSet<Number>(BTreeMap<Number, ()>.new(Total.self))
    for value in values { _ = try set.insert(value) }
    return set
}

private func table(_ values: some Sequence<Number>) throws -> HashSet<Number, Seen> {
    let set = HashSet<Number, Seen>(try seenMap(Hashing.self, Same.self, size: 4))
    for value in values { _ = try set.insert(value) }
    return set
}

private func drained<Held>(_ iterator: Iter<MutRef<Held>>) throws -> [MutRef<Held>] {
    var lent: [MutRef<Held>] = []
    while let held = try iterator.next() { lent.append(held) }
    return lent
}

/// Whether `lent` lies where one of `sets` says its element does.
private func lies(_ lent: MutRef<Number>, in sets: BTreeSet<Number>...) throws -> Swift.Bool {
    try sets.contains { (set: BTreeSet<Number>) in
        address(try set.getPlaced(lent.value, nodes)) == address(lent)
    }
}

@Test(.stdLocations) func aRangeOfATreeLendsWhereItsGettersSay() throws {
    let map = BTreeMap<Number, Number>.new(Total.self)
    for key in Number(0)..<30 { _ = try map.insert(key, key * 2) }
    let range = try map.rangePlaced(
        .Included(Number(5)), .Excluded(Number(25)), Integer<Number>.PartialOrd.self, Same.self, Total.self,
        Itself<Number>.self, nodes, { (key: MutRef<Number>) in key }, { (value: MutRef<Number>) in value })
    var expected: Number = 5
    while let (key, value) = try range.next() {
        #expect(key.value == expected)
        #expect(value.value == expected * 2)
        #expect(try address(map.getPlaced(expected, nodes)) == address(value))
        expected += 1
    }
    #expect(expected == 25)
    let set = try tree(0..<30)
    let lent = try drained(
        set.rangePlaced(
            .Unbounded, .Included(Number(20)), Integer<Number>.PartialOrd.self, Same.self, Total.self,
            Itself<Number>.self, nodes))
    #expect(lent.map(\.value) == Array(0...20))
    #expect(try lent.allSatisfy { (held: MutRef<Number>) in try lies(held, in: set) })
}

@Test(.stdLocations) func aRangeOfADequeLendsTheSlotsOfItsElements() throws {
    let deque = VecDeque<Number>(growth: VecGrowth(size: 4, align: 4))
    for value in Number(1)..<4 { try deque.pushBack(value) }
    try deque.pushFront(0)
    let row = ElementRow(4, 4)
    let lent = try drained(deque.rangePlaced(RustRange<Swift.UInt>(0, 3), row))
    #expect(lent.map(\.value) == [0, 1, 2])
    for (index, held) in lent.enumerated() {
        #expect(address(deque.getPlaced(Swift.UInt(index), row)) == address(held))
    }
}

@Test(.stdLocations) func operationsOnTreesLendTheElementsOfEither() throws {
    let sizes: [(Number, Number)] = [(20, 12), (2, 200), (200, 3)]
    for (own, others) in sizes {
        let set = try tree((0..<own).map { (value: Number) in value * 2 })
        let other = try tree((0..<others).map { (value: Number) in value * 3 })
        let (places, otherPlaces) = (set.elementsPlaced(nodes), other.elementsPlaced(nodes))
        let walks: [(Iter<MutRef<Number>>, Iter<Number>)] = [
            (places.union(otherPlaces), set.union(other)),
            (places.symmetricDifference(otherPlaces), set.symmetricDifference(other)),
            (try places.intersection(otherPlaces), try set.intersection(other)),
            (try places.difference(otherPlaces), try set.difference(other)),
        ]
        for (placed, plain) in walks {
            for held in try drained(placed) {
                #expect(try plain.next() == held.value)
                #expect(try lies(held, in: set, other))
            }
            #expect(try plain.next() == nil)
        }
    }
}

@Test(.stdLocations) func operationsOnTablesLendTheElementsOfEither() throws {
    let row = EntryRow(4, 4, 0, 4)
    let (own, other) = (try table(0..<8), try table(6..<9))
    let left = try drained(own.elementsPlaced(row).difference(other.elementsPlaced(row)))
    #expect(Swift.Set(left.map(\.value)) == Swift.Set(0..<6))
    for held in left {
        #expect(try address(own.getPlaced(held.value, row)) == address(held))
    }
}

@Test(.stdLocations) func getDisjointMutLendsWhereEachValueLies() throws {
    let map: HashMap<Number, Number, Seen> = try seenMap(Hashing.self, Same.self, size: 8)
    for key in Number(1)..<4 { _ = try map.insert(key, key * 10) }
    let row = EntryRow(8, 4, 0, 4)
    let found = try map.getDisjointPlaced(
        [3, 9, 1], Itself<Number>.self, Hashing.self, Same.self, SeenBuilding.self, row)
    #expect(found.map { (value: MutRef<Number>?) in value?.value } == [30, nil, 10])
    #expect(try address(map.getPlaced(3, row)) == address(found[0]))
}

@Test(.stdLocations) func getKeyValueLendsTheEntryWhereItLies() throws {
    let tree = BTreeMap<Number, Number>.new(Total.self)
    let table: HashMap<Number, Number, Seen> = try seenMap(Hashing.self, Same.self, size: 8)
    for key in Number(1)..<4 {
        _ = try tree.insert(key, key * 10)
        _ = try table.insert(key, key * 10)
    }
    let row = EntryRow(8, 4, 0, 4)
    let inTree = try #require(
        try tree.getKeyValuePlacedBorrowed(
            2, Itself<Number>.self, Total.self, nodes, { (key: MutRef<Number>) in key },
            { (value: MutRef<Number>) in value }))
    #expect(inTree.0.value == 2 && inTree.1.value == 20)
    #expect(try address(tree.getPlaced(2, nodes)) == address(inTree.1))
    let inTable = try #require(
        try table.getKeyValuePlacedBorrowed(
            3, Itself<Number>.self, Hashing.self, Same.self, SeenBuilding.self, row,
            { (key: MutRef<Number>) in key }, { (value: MutRef<Number>) in value }))
    #expect(inTable.0.value == 3 && inTable.1.value == 30)
    #expect(address(inTable.1) == address(inTable.0) + 4)
    let missing = try table.getKeyValuePlacedBorrowed(
        9, Itself<Number>.self, Hashing.self, Same.self, SeenBuilding.self, row,
        { (key: MutRef<Number>) in key }, { (value: MutRef<Number>) in value })
    #expect(missing == nil)
}

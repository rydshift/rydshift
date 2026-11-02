import Testing

@testable import RydshiftMirror

/// A key ordered by `key` alone and told apart from an equal one by `id`.
private struct Tagged {
    let key: Int32
    let id: Int32
}

private enum TagOrder: PartialOrdWitness, OrdWitness {
    typealias Value = Tagged
    typealias Other = Tagged
    typealias Comparing = TagOrder

    static func partialCmp(_ value: Tagged, _ other: Tagged, at location: Location) throws(Panic) -> Ordering? {
        Ordering.of(value.key, other.key)
    }

    static func cmp(_ value: Tagged, _ other: Tagged) throws(Panic) -> Ordering {
        Ordering.of(value.key, other.key)
    }
}

/// Equality by key, which panics where either key is 13.
private enum TagEq: PartialEqWitness {
    typealias Value = Tagged
    typealias Other = Tagged

    static func eq(_ value: Tagged, _ other: Tagged, at location: Location) throws(Panic) -> Swift.Bool {
        if value.key == 13 || other.key == 13 { try Panics.raise("compare 13", at: testPanicLocation) }
        return value.key == other.key
    }
}

/// The drops of a tree's keys, by id, and values, in order; the drop of a key whose id is fused
/// panics once it is written down.
private final class TreeDrops {
    var dropped: [Swift.String] = []
    var fused: Swift.Set<Int32> = []

    func dropKey(_ key: Tagged) throws(Panic) {
        dropped.append("key \(key.id)")
        if fused.contains(key.id) { try Panics.raise("drop of \(key.id)", at: testPanicLocation) }
    }

    func dropValue(_ value: Int32) throws(Panic) {
        dropped.append("value \(value)")
    }

    func dropPair(_ pair: (Tagged, Int32)) throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try dropKey(pair.0) }) { () throws(Panic) in
            try dropValue(pair.1)
        }
    }

    var entries: EntryDrops<Tagged, Int32> {
        EntryDrops(
            key: { (key: Tagged) throws(Panic) in try self.dropKey(key) },
            value: { (value: Int32) throws(Panic) in try self.dropValue(value) })
    }

    var elements: EntryDrops<Tagged, ()> {
        EntryDrops(key: { (key: Tagged) throws(Panic) in try self.dropKey(key) }, value: nil)
    }

    /// An owning iterator of pairs of `key` and `id`, each valued by its id.
    func pairs(_ pairs: [(Int32, Int32)]) -> Elements<(Tagged, Int32)> {
        Elements(pairs.map { (pair: (Int32, Int32)) in (Tagged(key: pair.0, id: pair.1), pair.1) }, .sequential)
            .dropping { (pair: (Tagged, Int32)) throws(Panic) in try self.dropPair(pair) }
    }
}

private let layout = SortLayout(size: 8, copy: false, freeze: true)

private func gathered(_ items: Iter<(Tagged, Int32)>, _ drops: TreeDrops) throws(Panic) -> BTreeMap<Tagged, Int32> {
    try BTreeMap<Tagged, Int32>.gathered(items, TagOrder.self, TagEq.self, layout, drops.entries)
}

@Test(.stdLocations) func aGatheredMapDropsItsIteratorThenTheEarlierPairsOfEqualKeys() throws {
    let drops = TreeDrops()
    let items = drops.pairs([(1, 1), (2, 2), (1, 3), (1, 4), (3, 5), (9, 6)]).take(5)
        .dropping { (pair: (Tagged, Int32)) throws(Panic) in try drops.dropPair(pair) }
    let map = try gathered(items, drops)
    #expect(drops.dropped == ["key 6", "value 6", "key 1", "value 1", "key 3", "value 3"])
    #expect(map.len == 3)
    #expect(try map.get(Tagged(key: 1, id: 0)) == 4)
    #expect(try map.get(Tagged(key: 2, id: 0)) == 2)
}

@Test(.stdLocations) func aGatheredMapWhoseEqualityPanicsDropsThePairItTookThoseLeftThenTheOnePeeked() throws {
    let drops = TreeDrops()
    let failed = panicked { () throws(Panic) in
        try gathered(drops.pairs([(2, 2), (13, 3), (1, 1), (13, 4)]), drops)
    }
    #expect(failed == "compare 13")
    // The pair kept before it, of key 1, is in the unfinished tree, which Rust leaks.
    #expect(drops.dropped == ["key 2", "value 2", "key 4", "value 4", "key 3", "value 3"])
}

@Test(.stdLocations) func aGatheredMapWhoseDropOfAPairPassedOverPanicsDropsThoseLeftThenTheOnePeeked() throws {
    let drops = TreeDrops()
    drops.fused = [1]
    let failed = panicked { () throws(Panic) in
        try gathered(drops.pairs([(5, 1), (5, 2), (5, 3), (6, 4)]), drops)
    }
    #expect(failed == "drop of 1")
    #expect(drops.dropped == ["key 1", "value 1", "key 3", "value 3", "key 4", "value 4", "key 2", "value 2"])
}

@Test(.stdLocations) func aGatheredMapWhoseIteratorPanicsDropsWhatItGathered() throws {
    let drops = TreeDrops()
    var given: Int32 = 0
    let items = FromFn { () throws(Panic) -> (Tagged, Int32)? in
        given += 1
        if given == 3 { try Panics.raise("third item", at: testPanicLocation) }
        return (Tagged(key: given, id: given), given)
    }.dropping { (pair: (Tagged, Int32)) throws(Panic) in try drops.dropPair(pair) }
    #expect(panicked { () throws(Panic) in try gathered(items, drops) } == "third item")
    #expect(drops.dropped == ["key 1", "value 1", "key 2", "value 2"])
}

@Test(.stdLocations) func aGatheredSetDropsTheEarlierOfEqualElements() throws {
    let drops = TreeDrops()
    let elements = Elements([Tagged(key: 3, id: 1), Tagged(key: 1, id: 2), Tagged(key: 3, id: 3)], .sequential)
    let set = try BTreeSet<Tagged>.gathered(elements, TagOrder.self, TagEq.self, layout, drops.elements)
    #expect(drops.dropped == ["key 1"])
    #expect(set.len == 2)
    #expect(try set.get(Tagged(key: 3, id: 0))?.id == 3)
}

@Test(.stdLocations) func anInsertOfAnEqualKeyDropsTheKeyGiven() throws {
    let drops = TreeDrops()
    let map = BTreeMap<Tagged, Int32>.new(TagOrder.self, drops.entries)
    #expect(try map.insert(Tagged(key: 1, id: 1), 10) == nil)
    #expect(try map.insert(Tagged(key: 1, id: 2), 20) == 10)
    #expect(drops.dropped == ["key 2"])
}

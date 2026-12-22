/// `btree_map::Entry`: made by one search, which every operation on the entry builds on, so an
/// entry compares its key with the map's keys once, as Rust's does.
public final class BTreeEntry<Key, Payload> {
    let map: BTreeMap<Key, Payload>
    let given: Key
    /// The pair of an occupied entry, which a vacant one's `insert_entry` makes.
    var kv: TreeHandle<Key, Payload>?
    /// Where a vacant entry inserts; nil where the map has no tree yet.
    var edge: TreeHandle<Key, Payload>?
    /// How the map's nodes are laid out, where the program reads where a value it lends lies.
    var row: NodeRow?

    init(_ map: BTreeMap<Key, Payload>, _ given: Key, _ kv: TreeHandle<Key, Payload>?, _ edge: TreeHandle<Key, Payload>?) {
        self.map = map
        self.given = given
        self.kv = kv
        self.edge = edge
    }

    public var key: Key { kv?.key ?? given }

    /// The same entry, whose value it lends where it lies in nodes laid out as `row`.
    public func laidOut(_ row: NodeRow) -> BTreeEntry<Key, Payload> {
        self.row = row
        return self
    }

    /// The place of the value of `kv`.
    func lentPlace(_ kv: TreeHandle<Key, Payload>) -> MutRef<Payload> {
        guard let row else { return map.place(kv) }
        return map.rowValuePlace(kv, row)
    }

    func inserted(_ value: Payload) -> MutRef<Payload> {
        defer { map.wrote() }
        return lentPlace(map.insert(at: edge, given, value))
    }

    /// The entry's value, or `value` inserted; an occupied entry drops `value`.
    public func orInsert(_ value: Payload) throws(Panic) -> MutRef<Payload> {
        guard let kv else { return inserted(value) }
        try map.drops.dropValue(value)
        return lentPlace(kv)
    }

    /// The drop of an entry no method consumed: the key a vacant one holds.
    public func drop() throws(Panic) {
        if kv == nil { try map.drops.dropKey(given) }
    }

    /// What `make` gives a vacant entry; a panic of it drops the key, as the entry unwinds.
    func making(_ make: () throws(Panic) -> Payload) throws(Panic) -> Payload {
        do {
            return try make()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try map.drops.dropKey(given) }
            throw panic
        }
    }

    public func orInsertWith(_ make: () throws(Panic) -> Payload) throws(Panic) -> MutRef<Payload> {
        guard let kv else { return inserted(try making(make)) }
        return lentPlace(kv)
    }

    public func orInsertWithKey(_ make: (Key) throws(Panic) -> Payload) throws(Panic) -> MutRef<Payload> {
        guard let kv else { return inserted(try making { () throws(Panic) in try make(given) }) }
        return lentPlace(kv)
    }

    public func orDefault<Making: DefaultWitness>(_ making: Making.Type) throws(Panic) -> MutRef<Payload>
    where Making.Value == Payload {
        try orInsertWith { () throws(Panic) in try Making.default() }
    }

    public func andModify(_ modify: (MutRef<Payload>) throws(Panic) -> Void) throws(Panic) -> BTreeEntry<Key, Payload> {
        if let kv { try modify(lentPlace(kv)) }
        return self
    }

    /// `and_modify` of a value that is an object, which a `&mut` of is the object.
    public func andModifyObject(_ modify: (Payload) throws(Panic) -> Void) throws(Panic) -> BTreeEntry<Key, Payload> {
        if let kv { try modify(kv.value) }
        return self
    }
}

/// The entry of either of `Entry`'s variants: an `OccupiedEntry` and a `VacantEntry` are the
/// entry itself, which a pattern tells apart.
extension BTreeEntry {
    /// Whether the entry holds a pair: `Entry::Occupied`.
    public var isOccupied: Swift.Bool { kv != nil }

    /// The pair of an occupied entry, which only an occupied entry's methods read.
    var pair: TreeHandle<Key, Payload> {
        guard let kv else { preconditionFailure("a vacant entry holds no pair") }
        return kv
    }

    /// `OccupiedEntry::get`.
    public func get() -> Payload { pair.value }

    /// `OccupiedEntry::get_mut` and `into_mut`.
    public func getMut() -> MutRef<Payload> { lentPlace(pair) }

    /// `OccupiedEntry::insert`: the value replaced, given back.
    public func insert(_ value: Payload) -> Payload {
        defer { map.wrote() }
        let held = pair
        let previous = held.value
        held.node.values[held.index] = value
        return previous
    }

    /// `OccupiedEntry::remove_entry`: the pair, taken out of the tree.
    public func removeEntry() -> (Key, Payload) {
        defer { map.wrote() }
        let removed = map.remove(at: pair)
        return (removed.key, removed.value)
    }

    /// `OccupiedEntry::remove`: the value, taken out with its key, which the map drops.
    public func remove() throws(Panic) -> Payload {
        let (key, value) = removeEntry()
        try map.drops.dropKey(key)
        return value
    }

    /// `insert_entry`: a vacant entry inserts `value`; an occupied one holds it in place of its
    /// value, which the map drops.
    public func insertEntry(_ value: Payload) throws(Panic) -> BTreeEntry<Key, Payload> {
        if kv == nil {
            kv = map.insert(at: edge, given, value)
            map.wrote()
        } else {
            let replaced = insert(value)
            try map.drops.dropValue(replaced)
        }
        return self
    }
}

extension BTreeMap {
    /// The entry of `key`: an occupied one drops `key`, as does a comparison that panics.
    public func entry(_ key: MapKey) throws(Panic) -> BTreeEntry<MapKey, Payload> {
        let found = try searching(key) { () throws(Panic) in try drops.dropKey(key) }
        switch found {
        case .kv(let kv):
            try drops.dropKey(key)
            return BTreeEntry(self, key, kv, nil)
        case .edge(let edge): return BTreeEntry(self, key, nil, edge)
        case nil: return BTreeEntry(self, key, nil, nil)
        }
    }

    /// `FromIterator` and `From<[(K, V); N]>`: the pairs gathered into a vector, which drops the
    /// iterator, sorted stably by key, then taken in order, of equal keys the last
    /// (`bulk_build_from_sorted_iter`), and pushed into the tree in order, which shapes it.
    public static func gathered<Ordered: OrdWitness, Comparing: PartialEqWitness>(
        _ items: Iter<(MapKey, Payload)>, _ ordered: Ordered.Type, _ comparing: Comparing.Type, _ layout: SortLayout,
        _ drops: EntryDrops<MapKey, Payload> = .none
    ) throws(Panic) -> BTreeMap<MapKey, Payload> where Ordered.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey {
        let pairs = try items.collectVec(.unknown).elements
        let map = new(ordered, drops)
        let kept = try sortedDistinct(
            pairs,
            { (left: (MapKey, Payload), right: (MapKey, Payload)) throws(Panic) in try Ordered.cmp(left.0, right.0) == .Less },
            { (left: (MapKey, Payload), right: (MapKey, Payload)) throws(Panic) in try Comparing.ne(left.0, right.0) },
            layout, { (pair: (MapKey, Payload)) throws(Panic) in try drops.dropPair(pair.0, pair.1) })
        if kept.isEmpty { return map }
        let (root, length) = TreeNode<MapKey, Payload>(height: 0).bulkPush(kept)
        map.root = root
        map.length = length
        return map
    }

    /// Moves every pair of `other` into this map, as `merge` does for `append`: a cursor goes
    /// through this map once, comparing its next key with each key of `other` in turn, and
    /// inserts before it or, for an equal key, takes the new value and drops the old, keeping its
    /// own key.
    public func append(_ other: BTreeMap<MapKey, Payload>) throws(Panic) {
        if other.length == 0 { return }
        defer { wrote() }
        guard let tree = root, length > 0 else {
            swap(with: other)
            return
        }
        let taken = other.pairs
        other.forget()
        try Appending(self, taken).merged(tree)
    }
}

/// An `append` under way: the pairs merged in, and the first key merged, a local of the whole
/// merge, which is kept to the end when it equals a key of the map.
final class Appending<Key, Payload> {
    let map: BTreeMap<Key, Payload>
    let taken: [(Key, Payload)]
    var firstKey: Key? = nil
    var index = 0

    init(_ map: BTreeMap<Key, Payload>, _ taken: [(Key, Payload)]) {
        self.map = map
        self.taken = taken
    }

    var drops: EntryDrops<Key, Payload> { map.drops }

    /// Drops the pairs not merged from `from` on and the first key: a panic while the first pair
    /// is merged drops it before the pairs not merged; one in the loop over the others drops them
    /// first.
    func dropRest(_ from: Swift.Int) throws(Panic) {
        let dropFirst = { () throws(Panic) in if let held = self.firstKey { try self.drops.dropKey(held) } }
        let dropOthers = { () throws(Panic) in try self.drops.dropPairs(Array(self.taken.dropFirst(from))) }
        if from == 1 {
            try Panics.withCleanup(dropFirst, dropOthers)
        } else {
            try Panics.withCleanup(dropOthers, dropFirst)
        }
    }

    /// Runs `step`; a comparison in it that panics drops the pair being merged, its value
    /// first, then those after.
    func comparing<Result>(_ step: () throws(Panic) -> Result) throws(Panic) -> Result {
        do {
            return try step()
        } catch let panic {
            let (key, value) = taken[index]
            Panics.unwinding(panic) { () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try self.drops.dropValue(value) }) { () throws(Panic) in
                    try Panics.withCleanup({ () throws(Panic) in try self.drops.dropKey(key) }) { () throws(Panic) in
                        try self.dropRest(self.index + 1)
                    }
                }
            }
            throw panic
        }
    }

    func merged(_ tree: TreeNode<Key, Payload>) throws(Panic) {
        let compare = map.compare
        var cursor = try comparing { () throws(Panic) in try tree.lowerBound(.included(taken[0].0), compare) }
        while index < taken.count {
            let (key, value) = taken[index]
            // The cursor is at the first key not less than the first key merged: one that
            // compares less there is a broken order, which Rust's cursor reports as unreachable.
            let first = index == 0
            while true {
                guard let next = cursor.nextKv() else {
                    let kv = map.insert(at: cursor, key, value)
                    cursor = TreeHandle(node: kv.node, index: kv.index + 1)
                    break
                }
                let ordering = try comparing { () throws(Panic) in try compare(next.key, key) }
                if ordering == .Equal {
                    let removed = map.remove(at: next)
                    // The old value goes in the closure that picks the new one. When its
                    // destructor panics the new value is lost with the closure's return, then this
                    // map's key and the merged key go, and the pairs not merged yet.
                    do {
                        try drops.dropValue(removed.value)
                    } catch let panic {
                        if first { firstKey = key }
                        let at = index
                        Panics.unwinding(panic) { () throws(Panic) in
                            try Panics.withCleanup({ () throws(Panic) in try self.drops.dropKey(removed.key) }) {
                                () throws(Panic) in
                                try Panics.withCleanup({ () throws(Panic) in
                                    if !first { try self.drops.dropKey(key) }
                                }) { () throws(Panic) in try self.dropRest(at + 1) }
                            }
                        }
                        throw panic
                    }
                    cursor = map.insert(at: removed.position, removed.key, value)
                    if first {
                        firstKey = key
                        break
                    }
                    do {
                        try drops.dropKey(key)
                    } catch let panic {
                        let at = index
                        Panics.unwinding(panic) { () throws(Panic) in try self.dropRest(at + 1) }
                        throw panic
                    }
                    break
                }
                if ordering == .Greater {
                    let kv = map.insert(at: cursor, key, value)
                    cursor = TreeHandle(node: kv.node, index: kv.index + 1)
                    break
                }
                if first {
                    try comparing { () throws(Panic) in
                        try Panics.raise(
                            displayed: Str("internal error: entered unreachable code: Cursor's peek_next should return None."),
                            at: StdLocations.current.collections.btreeMapMergeUnreachable)
                    }
                }
                cursor = next.nextLeafEdge()
            }
            index += 1
        }
        if let held = firstKey { try drops.dropKey(held) }
    }
}

/// The values sorted stably by `isLess`, then those `differ` keeps: of each run of equal ones the
/// last (`DedupSortedIter`), the others dropped as they are passed. A panic while they are sorted
/// drops them all; one while two are compared for equality drops the one it was taking, those
/// not yet looked at, then the one it peeked at, and leaks those already kept, as Rust's
/// unfinished tree does. A drop of one passed over that panics drops those not yet looked at,
/// then the one peeked at, as the peekable iterator's fields drop.
func sortedDistinct<Element>(
    _ values: [Element], _ isLess: @escaping (Element, Element) throws(Panic) -> Swift.Bool,
    _ differ: (Element, Element) throws(Panic) -> Swift.Bool, _ layout: SortLayout, _ dropValue: (Element) throws(Panic) -> Void
) throws(Panic) -> [Element] {
    var sorted = values
    do {
        try stableSort(&sorted, 0, sorted.count, isLess, layout)
    } catch let panic {
        let left = sorted
        Panics.unwinding(panic) { () throws(Panic) in try Panics.dropAll(left, dropValue) }
        throw panic
    }
    var kept: [Element] = []
    for index in sorted.indices {
        let next = sorted[index]
        if index + 1 == sorted.count {
            kept.append(next)
            break
        }
        let distinct: Swift.Bool
        do {
            distinct = try differ(next, sorted[index + 1])
        } catch let panic {
            let left = [next] + sorted[(index + 2)...] + [sorted[index + 1]]
            Panics.unwinding(panic) { () throws(Panic) in try Panics.dropAll(left, dropValue) }
            throw panic
        }
        if distinct {
            kept.append(next)
            continue
        }
        do {
            try dropValue(next)
        } catch let panic {
            let left = Array(sorted[(index + 2)...]) + [sorted[index + 1]]
            Panics.unwinding(panic) { () throws(Panic) in try Panics.dropAll(left, dropValue) }
            throw panic
        }
    }
    return kept
}

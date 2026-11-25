// A hash map in a place both sides of a call reach, where the other side holds its keys or its
// values otherwise: a view of the original whose every change is made the original's too, in the
// same buckets, as it ends (`Placing.swift`). Each member that changes the map, and each place and
// entry it lends, tests whether the map is a view as the change ends.

extension HashMap {
    /// The map as the other side of a call holds it, where both reach it as one place: a view each
    /// of whose changes, each key made back by `keyBack` and each value by `back`, is made this
    /// map's too, in the same bucket of a table of the same layout, and which then holds this
    /// one's values made `toward` again, as `Vec.placed` holds its elements: an object of the
    /// runtime's the view's caller puts in it and changes after is a view of this one's too. The
    /// view hashes and compares each key made back, so the keys' impls run as this map's would.
    public func placed<OtherKey, Other>(
        _ keyToward: @escaping (K) -> OtherKey, _ keyBack: @escaping (OtherKey) -> K,
        _ toward: @escaping (V) -> Other, _ back: @escaping (Other) -> V
    ) -> HashMap<OtherKey, Other, S> {
        if let source = placing?.source as? HashMap<OtherKey, Other, S> { return source }
        let writing = Placing(source: self) { [self] (changed: HashMap<OtherKey, Other, S>) in
            state = changed.state
            if changed.rehashed {
                changed.rehashed = false
                let hashing = changed.hashOf
                let comparing = changed.keyEq
                hashOf = { (key: K) throws(Panic) -> UInt64 in try hashing(keyToward(key)) }
                keyEq = { (key: K, other: K, location: Location) throws(Panic) -> Swift.Bool in
                    try comparing(keyToward(key), keyToward(other), location)
                }
            }
            table.takeBack(changed.table) { (entry: (key: OtherKey, value: Other)) -> (key: K, value: V) in
                (key: keyBack(entry.key), value: back(entry.value))
            }
            wrote()
        }
        let made = HashMap<OtherKey, Other, S>(
            state, viewHash(keyBack), viewEq(keyBack),
            table.mapped { (entry: (key: K, value: V)) -> (key: OtherKey, value: Other) in
                (key: keyToward(entry.key), value: toward(entry.value))
            },
            placing: writing)
        viewing.add { [weak self, weak made] () -> Swift.Bool in
            guard let self, let made else { return false }
            made.state = state
            made.hashOf = viewHash(keyBack)
            made.keyEq = viewEq(keyBack)
            made.table.takeBack(table) { (entry: (key: K, value: V)) -> (key: OtherKey, value: Other) in
                (key: keyToward(entry.key), value: toward(entry.value))
            }
            made.viewers?.refresh()
            return true
        }
        return made
    }

    /// How a view whose keys `keyBack` makes this map's hashes a key: as this map does now.
    func viewHash<OtherKey>(_ keyBack: @escaping (OtherKey) -> K) -> (OtherKey) throws(Panic) -> UInt64 {
        { [unowned self] (key: OtherKey) throws(Panic) -> UInt64 in try hashOf(keyBack(key)) }
    }

    /// How a view whose keys `keyBack` makes this map's compares two keys: as this map does now.
    func viewEq<OtherKey>(
        _ keyBack: @escaping (OtherKey) -> K
    ) -> (OtherKey, OtherKey, Location) throws(Panic) -> Swift.Bool {
        { [unowned self] (key: OtherKey, other: OtherKey, location: Location) throws(Panic) -> Swift.Bool in
            try keyEq(keyBack(key), keyBack(other), location)
        }
    }

    /// `placed` of a map whose keys both sides hold alike.
    public func placed<Other>(_ toward: @escaping (V) -> Other, _ back: @escaping (Other) -> V) -> HashMap<K, Other, S> {
        placed({ (key: K) in key }, { (key: K) in key }, toward, back)
    }

    /// `mem::replace` of the map a `&mut` is, and an assignment through one: it holds `other`'s
    /// entries and state, and what it held is a map of its own.
    public func replace(with other: HashMap<K, V, S>) -> HashMap<K, V, S> {
        defer { wrote() }
        let old = HashMap(state, hashOf, keyEq, table)
        state = other.state
        hashOf = other.hashOf
        keyEq = other.keyEq
        table = other.table
        rehashed = placing != nil
        return old
    }

    /// `mem::swap` of two maps.
    public func swap(with other: HashMap<K, V, S>) {
        if self === other { return }
        let held = replace(with: other)
        _ = other.replace(with: held)
    }
}

extension HashMap {
    /// What ends each change: a view makes it its source's, and a source makes each of its live
    /// views hold what it holds again (`Placing.swift`).
    func wrote() {
        placing?.written(self)
        viewers?.refresh()
    }

    /// The live views of this source, made as the first view is.
    var viewing: Viewers {
        if let viewers { return viewers }
        let made = Viewers()
        viewers = made
        return made
    }

    /// What a place or an entry of the map calls as a change through it ends, where the map is a
    /// view or the source of one.
    var changed: (() -> Void)? {
        placing == nil && viewers == nil ? nil : { [self] in wrote() }
    }
}

extension HashSet {
    /// The set as the other side of a call holds it, where both reach it as one place: a set of a
    /// view of this one's map (`HashMap.placed`), each of whose changes is made this set's too.
    public func placed<Other>(_ toward: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> HashSet<Other, S> {
        HashSet<Other, S>(map.placed(toward, back, { () in () }, { () in () }))
    }
}

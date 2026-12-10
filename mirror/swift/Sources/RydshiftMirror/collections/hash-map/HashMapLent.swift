// A map, or an entry of one, lent mutably to generic code that holds its values otherwise: a copy
// of its table, each value crossed, laid out as the table is, which the table takes back, each
// value crossed back, once the call ends and with it the borrow. An entry generic code gives back
// of the copy is the entry of the same bucket of the table the copy was made of.

extension RawTable {
    /// A copy of the table, each item made by `each`, which keeps the table it was made of.
    func lent<Lent>(_ each: (Element) -> Lent) -> RawTable<Lent> {
        let copy = mapped(each)
        copy.origin = self
        return copy
    }

    /// Takes the items of `lent`, a copy of it, each made by `back`, and the layout they are in.
    func takeBack<Lent>(_ lent: RawTable<Lent>, _ back: (Lent) -> Element) {
        let taken = lent.mapped(back)
        bucketMask = taken.bucketMask
        ctrl = taken.ctrl
        slots = taken.slots
        items = taken.items
        growthLeft = taken.growthLeft
    }
}

extension HashMap {
    /// The copy of the map lent mutably to the side that holds its values as `each` makes them.
    public func lent<Lent>(_ each: @escaping (Payload) -> Lent) -> HashMap<MapKey, Lent, Hasher> {
        HashMap<MapKey, Lent, Hasher>(
            state, hashOf, keyEq,
            table.lent { (entry: (key: MapKey, value: Payload)) -> (key: MapKey, value: Lent) in
                (key: entry.key, value: each(entry.value))
            })
    }

    /// Takes back what `lent`, its copy, holds once the borrow ends, each value made by `back`.
    public func takeBack<Lent>(_ lent: HashMap<MapKey, Lent, Hasher>, _ back: (Lent) -> Payload) {
        table.takeBack(lent.table) { (entry: (key: MapKey, value: Lent)) -> (key: MapKey, value: Payload) in
            (key: entry.key, value: back(entry.value))
        }
        wrote()
    }
}

extension HashEntry {
    /// The entry of the same bucket of a copy of its table, lent to the side that holds its values
    /// as `each` makes them.
    public func lent<Lent>(_ each: @escaping (Payload) -> Lent) -> HashEntry<Key, Lent> {
        HashEntry<Key, Lent>(
            table.lent { (entry: (key: Key, value: Payload)) -> (key: Key, value: Lent) in
                (key: entry.key, value: each(entry.value))
            },
            given, hash, index)
    }

    /// Takes back what the copy `lent` reaches holds once the borrow ends, each value made by
    /// `back`.
    public func takeBack<Lent>(_ lent: HashEntry<Key, Lent>, _ back: (Lent) -> Payload) {
        table.takeBack(lent.table) { (entry: (key: Key, value: Lent)) -> (key: Key, value: Payload) in
            (key: entry.key, value: back(entry.value))
        }
        changed?()
    }

    /// The entry of the same bucket of the table this one's copy was made of, which generic code
    /// gives back.
    public func givenBack<Taken>(_ taken: Taken.Type) -> HashEntry<Key, Taken> {
        guard let origin = table.origin as? RawTable<(key: Key, value: Taken)> else {
            fatalError("rydshift: an entry given back of a table that was lent of none")
        }
        return HashEntry<Key, Taken>(origin, given, hash, index)
    }
}

extension HashMap {
    /// The map as generic code on the other side of a call holds it: each value as that side
    /// holds the value's type, in the same bucket of a table of the same state. A view of another's
    /// place crossed back is that map, which holds each of its changes.
    public func crossed<Crossed, Failure: Swift.Error>(_ each: (Payload) throws(Failure) -> Crossed) throws(Failure) -> HashMap<MapKey, Crossed, Hasher> {
        if let source = placing?.source as? HashMap<MapKey, Crossed, Hasher> { return source }
        return HashMap<MapKey, Crossed, Hasher>(
            state, hashOf, keyEq,
            try table.mapped { (entry: (key: MapKey, value: Payload)) throws(Failure) -> (key: MapKey, value: Crossed) in
                (key: entry.key, value: try each(entry.value))
            })
    }

    /// The map moved to the side that holds its keys as `toward` makes them: each in the bucket it
    /// was in, which the hash of the key it is made of, read through `back`, keeps. A view of
    /// another's place crossed back is that map.
    public func crossedKeys<Other>(
        _ toward: @escaping (MapKey) -> Other, _ back: @escaping (Other) -> MapKey
    ) -> HashMap<Other, Payload, Hasher> {
        if let source = placing?.source as? HashMap<Other, Payload, Hasher> { return source }
        let hashOf = hashOf
        let keyEq = keyEq
        return HashMap<Other, Payload, Hasher>(
            state,
            { (key: Other) throws(Panic) -> UInt64 in try hashOf(back(key)) },
            { (key: Other, other: Other, location: Location) throws(Panic) -> Swift.Bool in
                try keyEq(back(key), back(other), location)
            },
            table.mapped { (entry: (key: MapKey, value: Payload)) -> (key: Other, value: Payload) in
                (key: toward(entry.key), value: entry.value)
            })
    }
}

extension HashSet {
    /// The set moved to the side that holds its values as `toward` makes them.
    public func crossed<Other>(_ toward: @escaping (Held) -> Other, _ back: @escaping (Other) -> Held) -> HashSet<Other, Hasher> {
        HashSet<Other, Hasher>(map.crossedKeys(toward, back))
    }
}

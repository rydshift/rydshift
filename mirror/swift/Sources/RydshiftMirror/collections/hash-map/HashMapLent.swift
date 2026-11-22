// A map, or an entry of one, lent mutably to generic code that holds its values otherwise: a copy
// of its table, each value crossed, laid out as the table is, which the table takes back, each
// value crossed back, once the call ends and with it the borrow. An entry generic code gives back
// of the copy is the entry of the same bucket of the table the copy was made of.

extension RawTable {
    /// A copy of the table, each item made by `each`, which keeps the table it was made of.
    func lent<Lent>(_ each: (T) -> Lent) -> RawTable<Lent> {
        let copy = mapped(each)
        copy.origin = self
        return copy
    }

    /// Takes the items of `lent`, a copy of it, each made by `back`, and the layout they are in.
    func takeBack<Lent>(_ lent: RawTable<Lent>, _ back: (Lent) -> T) {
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
    public func lent<Lent>(_ each: @escaping (V) -> Lent) -> HashMap<K, Lent, S> {
        HashMap<K, Lent, S>(
            state, hashOf, keyEq,
            table.lent { (entry: (key: K, value: V)) -> (key: K, value: Lent) in
                (key: entry.key, value: each(entry.value))
            })
    }

    /// Takes back what `lent`, its copy, holds once the borrow ends, each value made by `back`.
    public func takeBack<Lent>(_ lent: HashMap<K, Lent, S>, _ back: (Lent) -> V) {
        table.takeBack(lent.table) { (entry: (key: K, value: Lent)) -> (key: K, value: V) in
            (key: entry.key, value: back(entry.value))
        }
        placing?.written(self)
    }
}

extension HashEntry {
    /// The entry of the same bucket of a copy of its table, lent to the side that holds its values
    /// as `each` makes them.
    public func lent<Lent>(_ each: @escaping (V) -> Lent) -> HashEntry<K, Lent> {
        HashEntry<K, Lent>(
            table.lent { (entry: (key: K, value: V)) -> (key: K, value: Lent) in
                (key: entry.key, value: each(entry.value))
            },
            given, hash, index)
    }

    /// Takes back what the copy `lent` reaches holds once the borrow ends, each value made by
    /// `back`.
    public func takeBack<Lent>(_ lent: HashEntry<K, Lent>, _ back: (Lent) -> V) {
        table.takeBack(lent.table) { (entry: (key: K, value: Lent)) -> (key: K, value: V) in
            (key: entry.key, value: back(entry.value))
        }
        changed?()
    }

    /// The entry of the same bucket of the table this one's copy was made of, which generic code
    /// gives back.
    public func givenBack<Taken>(_ taken: Taken.Type) -> HashEntry<K, Taken> {
        guard let origin = table.origin as? RawTable<(key: K, value: Taken)> else {
            fatalError("rydshift: an entry given back of a table that was lent of none")
        }
        return HashEntry<K, Taken>(origin, given, hash, index)
    }
}

extension HashMap {
    /// The map as generic code on the other side of a call holds it: each value as that side
    /// holds the value's type, in the same bucket of a table of the same state. A view of another's
    /// place crossed back is that map, which holds each of its changes.
    public func crossed<Crossed, Failure: Swift.Error>(_ each: (V) throws(Failure) -> Crossed) throws(Failure) -> HashMap<K, Crossed, S> {
        if let source = placing?.source as? HashMap<K, Crossed, S> { return source }
        return HashMap<K, Crossed, S>(
            state, hashOf, keyEq,
            try table.mapped { (entry: (key: K, value: V)) throws(Failure) -> (key: K, value: Crossed) in
                (key: entry.key, value: try each(entry.value))
            })
    }

    /// The map moved to the side that holds its keys as `toward` makes them: each in the bucket it
    /// was in, which the hash of the key it is made of, read through `back`, keeps. A view of
    /// another's place crossed back is that map.
    public func crossedKeys<Other>(
        _ toward: @escaping (K) -> Other, _ back: @escaping (Other) -> K
    ) -> HashMap<Other, V, S> {
        if let source = placing?.source as? HashMap<Other, V, S> { return source }
        let hashOf = hashOf
        let keyEq = keyEq
        return HashMap<Other, V, S>(
            state,
            { (key: Other) throws(Panic) -> UInt64 in try hashOf(back(key)) },
            { (key: Other, other: Other, location: Location) throws(Panic) -> Swift.Bool in
                try keyEq(back(key), back(other), location)
            },
            table.mapped { (entry: (key: K, value: V)) -> (key: Other, value: V) in
                (key: toward(entry.key), value: entry.value)
            })
    }
}

extension HashSet {
    /// The set moved to the side that holds its values as `toward` makes them.
    public func crossed<Other>(_ toward: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> HashSet<Other, S> {
        HashSet<Other, S>(map.crossedKeys(toward, back))
    }
}

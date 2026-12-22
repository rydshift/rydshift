/// `Vec::dedup` and its family: each element compared with the last one kept before it, and
/// removed where they are the same.
extension Vec {
    /// `Vec::dedup`: each element compared, `eq`, with the last one kept before it, and removed
    /// where they are equal, as `dedup_by` compares.
    public func dedup<Equal: PartialEqWitness>(
        _ equal: Equal.Type, _ dropping: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Equal.Value == Held, Equal.Other == Held {
        try dedupByValue({ (current: Held, previous: Held) throws(Panic) in
            try Equal.eq(current, previous, at: StdLocations.current.collections.vecDedupEq)
        }, dropping)
    }

    /// `Vec::dedup_by_key`: the key of each element, then of the last one kept, compared by `eq`.
    /// Each element is handed to `key` as a reference to its place.
    /// The two keys are temporaries of the comparison, dropped the later first once it ends, as
    /// it panics too, and before what it removes.
    public func dedupByKey<Key, Equal: PartialEqWitness>(
        _ key: (MutRef<Held>) throws(Panic) -> Key, _ equal: Equal.Type,
        _ dropping: ((Held) throws(Panic) -> Void)? = nil, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Equal.Value == Key, Equal.Other == Key {
        try dedupBy({ (current: MutRef<Held>, previous: MutRef<Held>) throws(Panic) in
            let currentKey = try key(current)
            let previousKey: Key
            do throws(Panic) {
                previousKey = try key(previous)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try dropKey?(currentKey) }
                throw panic
            }
            let dropKeys = { () throws(Panic) -> Void in
                guard let dropKey else { return }
                try Panics.withCleanup({ () throws(Panic) in try dropKey(previousKey) }) { () throws(Panic) in
                    try dropKey(currentKey)
                }
            }
            let same: Swift.Bool
            do throws(Panic) {
                same = try Equal.eq(
                    currentKey, previousKey, at: StdLocations.current.collections.vecDedupByKeyEq)
            } catch let panic {
                Panics.unwinding(panic, dropKeys)
                throw panic
            }
            try dropKeys()
            return same
        }, dropping)
    }

    /// `Vec::dedup_by_key` of objects of the runtime's, where a `&mut` of one is the object.
    public func dedupByKeyValue<Key, Equal: PartialEqWitness>(
        _ key: (Held) throws(Panic) -> Key, _ equal: Equal.Type,
        _ dropping: ((Held) throws(Panic) -> Void)? = nil, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Equal.Value == Key, Equal.Other == Key {
        try dedupByKey(
            { (value: MutRef<Held>) throws(Panic) in try key(value.value) }, equal, dropping, dropKey)
    }

    /// `dedup_by` of objects of the runtime's, or of values compared as they are, where a
    /// `&mut` of one is the object.
    public func dedupByValue(
        _ sameBucket: (Held, Held) throws(Panic) -> Swift.Bool, _ dropping: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        try dedupBy({ (current: MutRef<Held>, previous: MutRef<Held>) throws(Panic) in
            try sameBucket(current.value, previous.value)
        }, dropping)
    }

    /// `Vec::dedup_by`: each element, and the last one kept before it, handed to `sameBucket` as
    /// references to their places, and the first removed where it says so, dropped by `dropping`
    /// as it is. A panic of `sameBucket` or of a drop leaves the elements not yet read behind
    /// those kept.
    public func dedupBy(
        _ sameBucket: (MutRef<Held>, MutRef<Held>) throws(Panic) -> Swift.Bool,
        _ dropping: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        try dedupBy(first: sameBucket, rest: sameBucket, dropping)
    }

    /// `dedup_by` by `first` until it finds a duplicate, and by `rest` after, as Rust's calls its
    /// closure from one loop, then from another.
    func dedupBy(
        first: (MutRef<Held>, MutRef<Held>) throws(Panic) -> Swift.Bool,
        rest: (MutRef<Held>, MutRef<Held>) throws(Panic) -> Swift.Bool,
        _ dropping: ((Held) throws(Panic) -> Void)?
    ) throws(Panic) {
        guard elements.count > 1 else { return }
        var written = 1
        var read = 1
        var found = false
        defer { elements.removeSubrange(written..<read) }
        while read < elements.count {
            let (current, previous) = (read, written - 1)
            let reading = MutRef(get: { self.elements[current] }, set: { value in self.elements[current] = value })
            let kept = MutRef(get: { self.elements[previous] }, set: { value in self.elements[previous] = value })
            let same = found ? try rest(reading, kept) : try first(reading, kept)
            if same { found = true }
            read += 1
            if !same {
                if written != current { elements[written] = elements[current] }
                written += 1
            } else if let dropping {
                try dropping(elements[current])
            }
        }
    }
}

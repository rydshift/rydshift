/// `hash_map::Entry`: made by one hash of its key and one search, which every operation on it
/// builds on, as Rust's does. A vacant entry has made room for itself.
public final class HashEntry<K, V> {
    let table: RawTable<(key: K, value: V)>
    let given: K
    let hash: UInt64
    /// The bucket of an occupied entry.
    var index: Swift.Int?

    init(_ table: RawTable<(key: K, value: V)>, _ given: K, _ hash: UInt64, _ index: Swift.Int?) {
        self.table = table
        self.given = given
        self.hash = hash
        self.index = index
    }

    /// The key an occupied entry holds, or the one a vacant entry was given.
    public var key: K {
        index.map { (index: Swift.Int) in table.item(index).key } ?? given
    }

    func inserted(_ value: V) -> MutRef<V> {
        let made = table.insertNoGrow(hash, (given, value))
        index = made
        return valuePlace(table, made)
    }

    /// The entry's value, or `value` inserted; an occupied entry drops `value` by `dropValue`.
    public func orInsert(_ value: V, _ dropValue: ((V) throws(Panic) -> Void)? = nil) throws(Panic) -> MutRef<V> {
        guard let index else { return inserted(value) }
        try dropValue?(value)
        return valuePlace(table, index)
    }

    /// The drop of the entry: a vacant one drops the key it was given, which an occupied one
    /// dropped as it was made.
    public func drop(_ dropKey: (K) throws(Panic) -> Void) throws(Panic) {
        if index == nil { try dropKey(given) }
    }

    /// What `make` gives, inserted: a panic of it drops the vacant entry, and so its key by
    /// `dropKey`, as it unwinds.
    func insertMade(_ make: () throws(Panic) -> V, _ dropKey: ((K) throws(Panic) -> Void)?) throws(Panic) -> MutRef<V> {
        let value: V
        do {
            value = try make()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropKey?(given) }
            throw panic
        }
        return inserted(value)
    }

    public func orInsertWith(
        _ make: () throws(Panic) -> V, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<V> {
        guard let index else { return try insertMade(make, dropKey) }
        return valuePlace(table, index)
    }

    /// `or_insert_with` of a closure with captures that Rust drops after its one call, or without
    /// calling it where the entry is occupied.
    public func orInsertWith(
        _ make: Owning<V>, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<V> {
        guard let index else {
            return try insertMade({ () throws(Panic) in
                try Panics.withCleanup(
                    { () throws(Panic) in try make.call() },
                    { () throws(Panic) in try make.drop() }
                )
            }, dropKey)
        }
        try make.drop()
        return valuePlace(table, index)
    }

    public func orInsertWithKey(
        _ make: (K) throws(Panic) -> V, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<V> {
        guard let index else { return try insertMade({ () throws(Panic) in try make(given) }, dropKey) }
        return valuePlace(table, index)
    }

    public func orDefault<Making: DefaultWitness>(
        _ making: Making.Type, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<V>
    where Making.Value == V {
        try orInsertWith({ () throws(Panic) in try Making.default() }, dropKey)
    }

    /// The entry, its value changed by `modify` where it is occupied.
    public func andModify(_ modify: (MutRef<V>) throws(Panic) -> Void) throws(Panic) -> HashEntry<K, V> {
        if let index { try modify(valuePlace(table, index)) }
        return self
    }

    /// `and_modify` of a value that is an object, which a `&mut` of is the object.
    public func andModifyObject(_ modify: (V) throws(Panic) -> Void) throws(Panic) -> HashEntry<K, V> {
        if let index { try modify(table.item(index).value) }
        return self
    }
}

/// The entry of either of `Entry`'s variants: an `OccupiedEntry` and a `VacantEntry` are the
/// entry itself, which a pattern tells apart.
extension HashEntry {
    /// Whether the entry holds a pair: `Entry::Occupied`.
    public var isOccupied: Swift.Bool { index != nil }

    /// The bucket of an occupied entry, which only an occupied entry's methods read.
    var bucket: Swift.Int {
        guard let index else { preconditionFailure("a vacant entry holds no pair") }
        return index
    }

    /// `OccupiedEntry::get`.
    public func get() -> V { table.item(bucket).value }

    /// `OccupiedEntry::get_mut` and `into_mut`.
    public func getMut() -> MutRef<V> { valuePlace(table, bucket) }

    /// `OccupiedEntry::insert`: the value replaced, given back.
    public func insert(_ value: V) -> V {
        let held = table.item(bucket)
        table.slots[bucket] = (held.key, value)
        return held.value
    }

    /// `OccupiedEntry::remove_entry`: the pair, taken out of the table.
    public func removeEntry() -> (K, V) {
        let removed = table.erase(bucket)
        return (removed.key, removed.value)
    }

    /// `OccupiedEntry::remove`: the value, taken out with its key, which `dropKey` drops.
    public func remove(_ dropKey: ((K) throws(Panic) -> Void)? = nil) throws(Panic) -> V {
        let (key, value) = removeEntry()
        try dropKey?(key)
        return value
    }

    /// `insert_entry`: a vacant entry inserts `value`; an occupied one holds it in place of its
    /// value, which `dropValue` drops.
    public func insertEntry(_ value: V, _ dropValue: ((V) throws(Panic) -> Void)? = nil) throws(Panic) -> HashEntry<K, V> {
        if index == nil {
            _ = inserted(value)
        } else {
            let replaced = insert(value)
            try dropValue?(replaced)
        }
        return self
    }
}

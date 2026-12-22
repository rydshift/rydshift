/// `hash_map::Entry`: made by one hash of its key and one search, which every operation on it
/// builds on, as Rust's does. A vacant entry has made room for itself.
public final class HashEntry<Key, Payload> {
    let table: RawTable<(key: Key, value: Payload)>
    let given: Key
    let hash: UInt64
    /// The bucket of an occupied entry.
    var index: Swift.Int?
    /// What a change through the entry calls as it ends, where its map is a view of another's
    /// place (`HashMap.placed`).
    let changed: (() -> Void)?
    /// How the map's entries are laid out, where the program reads where a value it lends lies.
    var row: EntryRow?

    init(
        _ table: RawTable<(key: Key, value: Payload)>, _ given: Key, _ hash: UInt64, _ index: Swift.Int?,
        _ changed: (() -> Void)? = nil
    ) {
        self.table = table
        self.given = given
        self.hash = hash
        self.index = index
        self.changed = changed
    }

    /// The key an occupied entry holds, or the one a vacant entry was given.
    public var key: Key {
        index.map { (index: Swift.Int) in table.item(index).key } ?? given
    }

    /// The same entry, whose value it lends where it lies in a table of `row`s.
    public func laidOut(_ row: EntryRow) -> HashEntry<Key, Payload> {
        self.row = row
        return self
    }

    /// The place of the value in the bucket `index`.
    func lentPlace(_ index: Swift.Int) -> MutRef<Payload> {
        let place = valuePlace(table, index, changed)
        guard let row else { return place }
        return place.placed(at: table.entryPlace(index, row).at(row.value))
    }

    func inserted(_ value: Payload) -> MutRef<Payload> {
        let made = table.insertNoGrow(hash, (given, value))
        index = made
        changed?()
        return lentPlace(made)
    }

    /// The entry's value, or `value` inserted; an occupied entry drops `value` by `dropValue`.
    public func orInsert(_ value: Payload, _ dropValue: ((Payload) throws(Panic) -> Void)? = nil) throws(Panic) -> MutRef<Payload> {
        guard let index else { return inserted(value) }
        try dropValue?(value)
        return lentPlace(index)
    }

    /// The drop of the entry: a vacant one drops the key it was given, which an occupied one
    /// dropped as it was made.
    public func drop(_ dropKey: (Key) throws(Panic) -> Void) throws(Panic) {
        if index == nil { try dropKey(given) }
    }

    /// What `make` gives, inserted: a panic of it drops the vacant entry, and so its key by
    /// `dropKey`, as it unwinds.
    func insertMade(_ make: () throws(Panic) -> Payload, _ dropKey: ((Key) throws(Panic) -> Void)?) throws(Panic) -> MutRef<Payload> {
        let value: Payload
        do {
            value = try make()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropKey?(given) }
            throw panic
        }
        return inserted(value)
    }

    public func orInsertWith(
        _ make: () throws(Panic) -> Payload, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<Payload> {
        guard let index else { return try insertMade(make, dropKey) }
        return lentPlace(index)
    }

    /// `or_insert_with` of a closure with captures that Rust drops after its one call, or without
    /// calling it where the entry is occupied.
    public func orInsertWith(
        _ make: Owning<Payload>, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<Payload> {
        guard let index else {
            return try insertMade({ () throws(Panic) in
                try Panics.withCleanup(
                    { () throws(Panic) in try make.call() },
                    { () throws(Panic) in try make.drop() }
                )
            }, dropKey)
        }
        try make.drop()
        return lentPlace(index)
    }

    public func orInsertWithKey(
        _ make: (Key) throws(Panic) -> Payload, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<Payload> {
        guard let index else { return try insertMade({ () throws(Panic) in try make(given) }, dropKey) }
        return lentPlace(index)
    }

    public func orDefault<Making: DefaultWitness>(
        _ making: Making.Type, _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<Payload>
    where Making.Value == Payload {
        try orInsertWith({ () throws(Panic) in try Making.default() }, dropKey)
    }

    /// The entry, its value changed by `modify` where it is occupied.
    public func andModify(_ modify: (MutRef<Payload>) throws(Panic) -> Void) throws(Panic) -> HashEntry<Key, Payload> {
        if let index { try modify(lentPlace(index)) }
        return self
    }

    /// `and_modify` of a value that is an object, which a `&mut` of is the object.
    public func andModifyObject(_ modify: (Payload) throws(Panic) -> Void) throws(Panic) -> HashEntry<Key, Payload> {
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
    public func get() -> Payload { table.item(bucket).value }

    /// `OccupiedEntry::get_mut` and `into_mut`.
    public func getMut() -> MutRef<Payload> { lentPlace(bucket) }

    /// `OccupiedEntry::insert`: the value replaced, given back.
    public func insert(_ value: Payload) -> Payload {
        let held = table.item(bucket)
        table.slots[bucket] = (held.key, value)
        changed?()
        return held.value
    }

    /// `OccupiedEntry::remove_entry`: the pair, taken out of the table.
    public func removeEntry() -> (Key, Payload) {
        let removed = table.erase(bucket)
        changed?()
        return (removed.key, removed.value)
    }

    /// `OccupiedEntry::remove`: the value, taken out with its key, which `dropKey` drops.
    public func remove(_ dropKey: ((Key) throws(Panic) -> Void)? = nil) throws(Panic) -> Payload {
        let (key, value) = removeEntry()
        try dropKey?(key)
        return value
    }

    /// `insert_entry`: a vacant entry inserts `value`; an occupied one holds it in place of its
    /// value, which `dropValue` drops.
    public func insertEntry(_ value: Payload, _ dropValue: ((Payload) throws(Panic) -> Void)? = nil) throws(Panic) -> HashEntry<Key, Payload> {
        if index == nil {
            _ = inserted(value)
        } else {
            let replaced = insert(value)
            try dropValue?(replaced)
        }
        return self
    }
}

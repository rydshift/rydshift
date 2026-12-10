// `HashMap::new` and `HashMap::with_capacity`, of a `RandomState`, and what the map's
// operations read a table's places and counts by.

extension HashMap where Hasher == RandomState {
    /// `HashMap::new`.
    public static func new<Hashing: HashWitness, Comparing: PartialEqWitness>(
        _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<MapKey, Payload, RandomState>
    where Hashing.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey {
        try with(state: RandomState(), capacity: 0, hashing, comparing, RandomState.BuildHasher.self, size, group)
    }

    /// `HashMap::with_capacity`.
    public static func withCapacity<Hashing: HashWitness, Comparing: PartialEqWitness>(
        _ capacity: Swift.UInt, _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ size: Swift.Int?,
        _ group: TableGroup
    ) throws(Panic) -> HashMap<MapKey, Payload, RandomState>
    where Hashing.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey {
        try with(
            state: RandomState(), capacity: capacity, hashing, comparing, RandomState.BuildHasher.self, size, group)
    }
}

/// The place of the value in bucket `index` of `table`, which calls `changed` as a write through
/// it ends, where the table's map is a view of another's place.
func valuePlace<Key, Payload>(
    _ table: RawTable<(key: Key, value: Payload)>, _ index: Swift.Int, _ changed: (() -> Void)? = nil
) -> MutRef<Payload> {
    guard let changed else {
        return MutRef(
            get: { table.item(index).value },
            set: { (written: Payload) in table.slots[index] = (table.item(index).key, written) })
    }
    return MutRef(
        get: { table.item(index).value },
        set: { (written: Payload) in
            table.slots[index] = (table.item(index).key, written)
            changed()
        })
}

/// A count of entries, which a table cannot hold more of than an `isize` counts.
func counted(_ count: Swift.UInt) throws(Panic) -> Swift.Int {
    guard let held = Swift.Int(exactly: count) else { try capacityOverflow() }
    return held
}

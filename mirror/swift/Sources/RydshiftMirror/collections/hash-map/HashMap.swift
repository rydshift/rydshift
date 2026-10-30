/// `HashMap<K, V, S>`: its entries in hashbrown's table, so a map iterates in the order its
/// hashes give and grows when Rust's does. Each operation hashes the key it is given once, with
/// a hasher the state makes, and compares it with stored keys in the order Rust's does. The map
/// is made with how its keys hash and compare, as only some of Rust's methods are handed them.
public final class HashMap<K, V, S> {
    public private(set) var state: S
    /// The hash of a key, by a hasher `state` makes.
    var hashOf: (K) throws(Panic) -> UInt64
    /// `PartialEq::eq` of two keys.
    var keyEq: (K, K) throws(Panic) -> Swift.Bool
    var table: RawTable<(key: K, value: V)>

    init(
        _ state: S, _ hashOf: @escaping (K) throws(Panic) -> UInt64,
        _ keyEq: @escaping (K, K) throws(Panic) -> Swift.Bool, _ table: RawTable<(key: K, value: V)>
    ) {
        self.state = state
        self.hashOf = hashOf
        self.keyEq = keyEq
        self.table = table
    }

    /// A map of `state`, with room for `capacity` entries of `size` bytes.
    public static func with<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        state: S, capacity: Swift.UInt, _ hashing: Hashing.Type, _ comparing: Comparing.Type,
        _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<K, V, S>
    where Hashing.Value == K, Comparing.Value == K, Comparing.Other == K, Building.Value == S {
        HashMap(
            state,
            { (key: K) throws(Panic) -> UInt64 in try Building.hashOne(state, key, Hashing.self) },
            { (key: K, other: K) throws(Panic) -> Swift.Bool in try Comparing.eq(key, other) },
            try RawTable.withCapacity(try counted(capacity), group, size))
    }

    /// `HashMap::with_hasher`.
    public static func withHasher<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        _ state: S, _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ building: Building.Type,
        _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<K, V, S>
    where Hashing.Value == K, Comparing.Value == K, Comparing.Other == K, Building.Value == S {
        try with(state: state, capacity: 0, hashing, comparing, building, size, group)
    }

    /// `HashMap::with_capacity_and_hasher`.
    public static func withCapacityAndHasher<
        Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ capacity: Swift.UInt, _ state: S, _ hashing: Hashing.Type, _ comparing: Comparing.Type,
        _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<K, V, S>
    where Hashing.Value == K, Comparing.Value == K, Comparing.Other == K, Building.Value == S {
        try with(state: state, capacity: capacity, hashing, comparing, building, size, group)
    }

    /// `mem::replace` of the map a `&mut` is, and an assignment through one: it holds `other`'s
    /// entries and state, and what it held is a map of its own.
    public func replace(with other: HashMap<K, V, S>) -> HashMap<K, V, S> {
        let old = HashMap(state, hashOf, keyEq, table)
        state = other.state
        hashOf = other.hashOf
        keyEq = other.keyEq
        table = other.table
        return old
    }

    /// `mem::swap` of two maps.
    public func swap(with other: HashMap<K, V, S>) {
        let held = replace(with: other)
        _ = other.replace(with: held)
    }

    /// A map of `state` that holds each of `items`, inserted in turn: `FromIterator`, and `From`
    /// of an array.
    public static func gathered<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        _ items: Iter<(K, V)>, _ state: S, _ hashing: Hashing.Type, _ comparing: Comparing.Type,
        _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<K, V, S>
    where Hashing.Value == K, Comparing.Value == K, Comparing.Other == K, Building.Value == S {
        let map = try withHasher(state, hashing, comparing, building, size, group)
        try map.extend(items)
        return map
    }

    func rehash(_ entry: (key: K, value: V)) throws(Panic) -> UInt64 {
        try hashOf(entry.key)
    }

    public var len: Swift.UInt { Swift.UInt(table.items) }

    public var isEmpty: Swift.Bool { table.items == 0 }

    public var capacity: Swift.UInt { Swift.UInt(table.capacity) }

    /// The bucket of the entry of `key`, which an empty map does not hash for (`get`).
    func located(_ key: K) throws(Panic) -> Swift.Int? {
        if table.items == 0 { return nil }
        return try table.find(try hashOf(key)) { (entry: (key: K, value: V)) throws(Panic) in try keyEq(key, entry.key) }
    }

    func place(_ index: Swift.Int) -> MutRef<V> {
        valuePlace(table, index)
    }

    /// The entry of `key`: the key is hashed and searched for, each stored key asked whether it
    /// is `key` (`rustc_entry`), and a vacant entry makes room for one more.
    public func entry(_ key: K) throws(Panic) -> HashEntry<K, V> {
        let hash = try hashOf(key)
        let found = try table.find(hash) { (entry: (key: K, value: V)) throws(Panic) in try keyEq(entry.key, key) }
        if found == nil { try table.reserve(1, rehash) }
        return HashEntry(table, key, hash, found)
    }

    /// Inserts the pair, or replaces the value of an equal key, which keeps its key. The key is
    /// hashed, the map makes room, and then the key is compared.
    public func insert(_ key: K, _ value: V) throws(Panic) -> V? {
        let hash = try hashOf(key)
        try table.reserve(1, rehash)
        let placed = try table.findOrInsertIndex(hash) { (entry: (key: K, value: V)) throws(Panic) in
            try keyEq(key, entry.key)
        }
        if placed.found {
            let previous = table.item(placed.index)
            table.slots[placed.index] = (previous.key, value)
            return previous.value
        }
        table.insert(at: placed.index, hash, (key, value))
        return nil
    }

    public func get(_ key: K) throws(Panic) -> V? {
        try located(key).map { (index: Swift.Int) in table.item(index).value }
    }

    public func getKeyValue(_ key: K) throws(Panic) -> (K, V)? {
        try located(key).map { (index: Swift.Int) in
            let entry = table.item(index)
            return (entry.key, entry.value)
        }
    }

    public func getMut(_ key: K) throws(Panic) -> MutRef<V>? {
        try located(key).map(place)
    }

    public func containsKey(_ key: K) throws(Panic) -> Swift.Bool {
        try located(key) != nil
    }

    /// `Index`: the value of `key`, which there must be.
    public func index(_ key: K) throws(Panic) -> V {
        guard let index = try located(key) else { try Panics.raise("no entry found for key") }
        return table.item(index).value
    }

    /// Removes the entry of `key`, which even an empty map hashes for, and gives it back.
    public func removeEntry(_ key: K) throws(Panic) -> (K, V)? {
        let hash = try hashOf(key)
        let found = try table.find(hash) { (entry: (key: K, value: V)) throws(Panic) in try keyEq(key, entry.key) }
        return found.map { (index: Swift.Int) in
            let entry = table.erase(index)
            return (entry.key, entry.value)
        }
    }

    public func remove(_ key: K) throws(Panic) -> V? {
        try removeEntry(key).map { (entry: (K, V)) in entry.1 }
    }

    /// Makes room for `additional` more entries, hashing every key again when entries move.
    public func reserve(_ additional: Swift.UInt) throws(Panic) {
        try table.reserve(try counted(additional), rehash)
    }

    public func shrinkTo(_ minimum: Swift.UInt) throws(Panic) {
        try table.shrink(to: Swift.Int(clamping: minimum), rehash)
    }

    public func shrinkToFit() throws(Panic) {
        try table.shrink(to: 0, rehash)
    }

    /// Empties the map, which keeps its room.
    public func clear() {
        table.clearNoDrop()
    }

    /// The drop of the map, as hashbrown's: the state, then each entry in the order the map
    /// iterates, its key then its value; a panic leaves the entries after it undropped.
    public func drop(
        _ dropState: (S) throws(Panic) -> Void, _ dropKey: (K) throws(Panic) -> Void,
        _ dropValue: (V) throws(Panic) -> Void
    ) throws(Panic) {
        let dropped = entries
        table.clearNoDrop()
        try Panics.withCleanup({ () throws(Panic) in try dropState(state) }) { () throws(Panic) in
            for entry in dropped {
                try Panics.withCleanup({ () throws(Panic) in try dropKey(entry.key) }) { () throws(Panic) in
                    try dropValue(entry.value)
                }
            }
        }
    }

    /// The entries, in the order the map iterates.
    var entries: [(key: K, value: V)] {
        table.fullIndices().map(table.item)
    }

    public func keys() -> Listed<K> {
        Listed(entries.map { (entry: (key: K, value: V)) in entry.key })
    }

    public func values() -> Listed<V> {
        Listed(entries.map { (entry: (key: K, value: V)) in entry.value })
    }

    public func valuesMut() -> Listed<MutRef<V>> {
        Listed(table.fullIndices().map(place))
    }

    public func iter() -> Listed<(K, V)> {
        Listed(entries.map { (entry: (key: K, value: V)) in (entry.key, entry.value) })
    }

    public func iterMut() -> Listed<(K, MutRef<V>)> {
        Listed(table.fullIndices().map { (index: Swift.Int) in (table.item(index).key, place(index)) })
    }

    /// The map turned into an iterator of its entries.
    public func intoIter() -> Listed<(K, V)> {
        iter()
    }

    /// Takes every entry out, in the order the map iterates; the map keeps its room.
    public func drain() -> Listed<(K, V)> {
        let taken = iter()
        table.clearNoDrop()
        return taken
    }

    /// Removes the entries `keep` says not to keep, in the order the map iterates; a panic of
    /// `keep` stops it there.
    public func retain(_ keep: (K, MutRef<V>) throws(Panic) -> Swift.Bool) throws(Panic) {
        for index in table.fullIndices() where !(try keep(table.item(index).key, place(index))) {
            table.erase(index)
        }
    }

    /// `retain` of values that are objects, which a `&mut` of is the object.
    public func retainObjects(_ keep: (K, V) throws(Panic) -> Swift.Bool) throws(Panic) {
        for index in table.fullIndices() {
            let entry = table.item(index)
            if !(try keep(entry.key, entry.value)) { table.erase(index) }
        }
    }

    /// Reserves for what `items` holds, as `extend` does: all of its hint into an empty map, half
    /// otherwise; then inserts each.
    public func extend(_ items: Iter<(K, V)>) throws(Panic) {
        let (hint, _) = try items.sizeHint()
        try reserve(isEmpty ? hint : hint / 2 + hint % 2)
        while let entry = try items.next() {
            _ = try insert(entry.0, entry.1)
        }
    }
}

extension HashMap where S == RandomState {
    /// `HashMap::new`.
    public static func new<Hashing: HashWitness, Comparing: PartialEqWitness>(
        _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<K, V, RandomState>
    where Hashing.Value == K, Comparing.Value == K, Comparing.Other == K {
        try with(state: RandomState(), capacity: 0, hashing, comparing, RandomState.BuildHasher.self, size, group)
    }

    /// `HashMap::with_capacity`.
    public static func withCapacity<Hashing: HashWitness, Comparing: PartialEqWitness>(
        _ capacity: Swift.UInt, _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ size: Swift.Int?,
        _ group: TableGroup
    ) throws(Panic) -> HashMap<K, V, RandomState>
    where Hashing.Value == K, Comparing.Value == K, Comparing.Other == K {
        try with(
            state: RandomState(), capacity: capacity, hashing, comparing, RandomState.BuildHasher.self, size, group)
    }
}

/// The place of the value in bucket `index` of `table`.
func valuePlace<K, V>(_ table: RawTable<(key: K, value: V)>, _ index: Swift.Int) -> MutRef<V> {
    MutRef(
        get: { table.item(index).value },
        set: { (written: V) in table.slots[index] = (table.item(index).key, written) })
}

/// A count of entries, which a table cannot hold more of than an `isize` counts.
func counted(_ count: Swift.UInt) throws(Panic) -> Swift.Int {
    guard let held = Swift.Int(exactly: count) else { try capacityOverflow() }
    return held
}

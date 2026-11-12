/// `HashMap<K, V, S>`: its entries in hashbrown's table, so a map iterates in the order its
/// hashes give and grows when Rust's does. Each operation hashes the key it is given once, with
/// a hasher the state makes, and compares it with stored keys in the order Rust's does. The map
/// is made with how its keys hash and compare, as only some of Rust's methods are handed them.
public final class HashMap<K, V, S> {
    public private(set) var state: S
    /// The hash of a key, by a hasher `state` makes.
    var hashOf: (K) throws(Panic) -> UInt64
    /// `PartialEq::eq` of two keys.
    var keyEq: (K, K, Location) throws(Panic) -> Swift.Bool
    var table: RawTable<(key: K, value: V)>
    init(
        _ state: S, _ hashOf: @escaping (K) throws(Panic) -> UInt64,
        _ keyEq: @escaping (K, K, Location) throws(Panic) -> Swift.Bool, _ table: RawTable<(key: K, value: V)>
    ) {
        self.state = state
        self.hashOf = hashOf
        self.keyEq = keyEq
        self.table = table
    }
    /// The map as generic code on the other side of a call holds it: each value as that side
    /// holds the value's type, in the same bucket of a table of the same state.
    public func crossed<Crossed>(_ each: (V) throws(Panic) -> Crossed) throws(Panic) -> HashMap<K, Crossed, S> {
        HashMap<K, Crossed, S>(
            state, hashOf, keyEq,
            try table.mapped { (entry: (key: K, value: V)) throws(Panic) -> (key: K, value: Crossed) in
                (key: entry.key, value: try each(entry.value))
            })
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
            { (key: K, other: K, location: Location) throws(Panic) -> Swift.Bool in
                try Comparing.eq(key, other, at: location)
            },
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
        if self === other { return }
        let held = replace(with: other)
        _ = other.replace(with: held)
    }

    /// A map of the state `state` makes that holds each of `items`, inserted in turn:
    /// `FromIterator`, and `From` of an array, which makes the state once it holds the iterator.
    /// A panic drops the iterator, then the map, its state by `dropState` and its entries by
    /// `drops`, as they unwind out of `from_iter`.
    public static func gathered<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        _ items: Iter<(K, V)>, _ state: () throws(Panic) -> S, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup,
        _ drops: EntryDrops<K, V> = .none, _ dropState: ((S) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> HashMap<K, V, S>
    where Hashing.Value == K, Comparing.Value == K, Comparing.Other == K, Building.Value == S {
        let map = try items.owning { () throws(Panic) in
            try withHasher(try state(), hashing, comparing, building, size, group)
        }
        do {
            try map.extend(items, drops)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try map.drop(dropState, drops) }
            throw panic
        }
        return map
    }

    func rehash(_ entry: (key: K, value: V)) throws(Panic) -> UInt64 {
        try hashOf(entry.key)
    }

    /// What drops an entry the table drops itself, where `drops` drops anything.
    func entryDrop(_ drops: EntryDrops<K, V>) -> (((key: K, value: V)) throws(Panic) -> Void)? {
        if drops.key == nil && drops.value == nil { return nil }
        return { (entry: (key: K, value: V)) throws(Panic) in try drops.dropPair(entry.key, entry.value) }
    }

    public var len: Swift.UInt { Swift.UInt(table.items) }

    public var isEmpty: Swift.Bool { table.items == 0 }

    public var capacity: Swift.UInt { Swift.UInt(table.capacity) }

    /// The bucket of the entry of `key`, which an empty map does not hash for (`get`).
    func located(_ key: K) throws(Panic) -> Swift.Int? {
        if table.items == 0 { return nil }
        return try table.find(try hashOf(key)) { (entry: (key: K, value: V)) throws(Panic) in
            try keyEq(key, entry.key, StdLocations.current.collections.hashMapEquivalentKey)
        }
    }

    func locatedBorrowed<
        Q, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Q, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> Swift.Int?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
        Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
    {
        if table.items == 0 { return nil }
        let hash = try Building.hashOne(state, key, hashing)
        return try table.find(hash) { (entry: (key: K, value: V)) throws(Panic) in
            try Comparing.eq(
                key, try Borrowing.borrow(entry.key),
                at: StdLocations.current.collections.hashMapEquivalentKey)
        }
    }

    func place(_ index: Swift.Int) -> MutRef<V> {
        valuePlace(table, index)
    }

    /// The entry of `key`: the key is hashed and searched for, each stored key asked whether it
    /// is `key` (`rustc_entry`), and a vacant entry makes room for one more. An occupied entry
    /// drops `key` before it is made, and a panic drops it as it unwinds.
    public func entry(_ key: K, _ drops: EntryDrops<K, V> = .none) throws(Panic) -> HashEntry<K, V> {
        let hash: UInt64
        let found: Swift.Int?
        do {
            hash = try hashOf(key)
            found = try table.find(hash) { (entry: (key: K, value: V)) throws(Panic) in
                try keyEq(entry.key, key, StdLocations.current.collections.hashMapEquivalentKey)
            }
            if found == nil { try table.reserve(1, rehash, entryDrop(drops)) }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try drops.dropKey(key) }
            throw panic
        }
        if found != nil { try drops.dropKey(key) }
        return HashEntry(table, key, hash, found)
    }

    /// Inserts the pair, or replaces the value of an equal key, which keeps its key and drops
    /// `key`. The key is hashed, the map makes room, and then the key is compared; a panic in any
    /// of them drops the value, then the key, the parameters of the frame it unwinds.
    public func insert(_ key: K, _ value: V, _ drops: EntryDrops<K, V> = .none) throws(Panic) -> V? {
        let hash: UInt64
        let placed: (found: Swift.Bool, index: Swift.Int)
        do {
            hash = try hashOf(key)
            try table.reserve(1, rehash, entryDrop(drops))
            placed = try table.findOrInsertIndex(hash) { (entry: (key: K, value: V)) throws(Panic) in
                try keyEq(key, entry.key, StdLocations.current.collections.hashMapEquivalentKey)
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try drops.dropValue(value)
                try drops.dropKey(key)
            }
            throw panic
        }
        if placed.found {
            let previous = table.item(placed.index)
            table.slots[placed.index] = (previous.key, value)
            try drops.dropKey(key)
            return previous.value
        }
        table.insert(at: placed.index, hash, (key, value))
        return nil
    }

    public func get(_ key: K) throws(Panic) -> V? {
        try located(key).map { (index: Swift.Int) in table.item(index).value }
    }

    public func getBorrowed<
        Q, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Q, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> V?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
        Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building)
            .map { (index: Swift.Int) in table.item(index).value }
    }

    public func getKeyValueBorrowed<
        Q, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Q, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> (K, V)?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
        Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building).map { (index: Swift.Int) in
            let entry = table.item(index)
            return (entry.key, entry.value)
        }
    }

    public func getMutBorrowed<
        Q, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Q, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> MutRef<V>?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
        Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building).map(place)
    }

    public func containsKeyBorrowed<
        Q, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Q, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
        Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building) != nil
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
    /// `Index` by a key the map's keys borrow as, which there must be.
    public func indexBorrowed<
        Q, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Q, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, at location: Location
    ) throws(Panic) -> V
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
        Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
    {
        guard let index = try locatedBorrowed(key, borrowing, hashing, comparing, building) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return table.item(index).value
    }

    public func index(_ key: K, at location: Location) throws(Panic) -> V {
        guard let index = try located(key) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return table.item(index).value
    }

    /// Removes the entry of `key`, which even an empty map hashes for, and gives it back.
    public func removeEntry(_ key: K) throws(Panic) -> (K, V)? {
        let hash = try hashOf(key)
        let found = try table.find(hash) { (entry: (key: K, value: V)) throws(Panic) in
            try keyEq(key, entry.key, StdLocations.current.collections.hashMapEquivalentKey)
        }
        return found.map { (index: Swift.Int) in
            let entry = table.erase(index)
            return (entry.key, entry.value)
        }
    }

    public func removeEntryBorrowed<
        Q, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Q, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> (K, V)?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
        Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
    {
        let hash = try Building.hashOne(state, key, hashing)
        let found = try table.find(hash) { (entry: (key: K, value: V)) throws(Panic) in
            try Comparing.eq(
                key, try Borrowing.borrow(entry.key),
                at: StdLocations.current.collections.hashMapEquivalentKey)
        }
        return found.map { (index: Swift.Int) in
            let entry = table.erase(index)
            return (entry.key, entry.value)
        }
    }

    public func removeBorrowed<
        Q, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Q, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type,
        _ drops: EntryDrops<K, V> = .none
    ) throws(Panic) -> V?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
        Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
    {
        guard let entry = try removeEntryBorrowed(key, borrowing, hashing, comparing, building)
        else { return nil }
        try drops.dropKey(entry.0)
        return entry.1
    }

    /// Removes the entry of `key`, dropping the key it held, and gives back its value.
    public func remove(_ key: K, _ drops: EntryDrops<K, V> = .none) throws(Panic) -> V? {
        guard let entry = try removeEntry(key) else { return nil }
        try drops.dropKey(entry.0)
        return entry.1
    }

    /// Makes room for `additional` more entries, hashing every key again when entries move.
    public func reserve(_ additional: Swift.UInt, _ drops: EntryDrops<K, V> = .none) throws(Panic) {
        try table.reserve(additional, rehash, entryDrop(drops))
    }

    public func shrinkTo(_ minimum: Swift.UInt) throws(Panic) {
        try table.shrink(to: Swift.Int(clamping: minimum), rehash)
    }

    public func shrinkToFit() throws(Panic) {
        try table.shrink(to: 0, rehash)
    }

    /// Empties the map, which keeps its room, dropping each entry in the order the map iterates.
    /// A destructor that panics leaves the rest undropped, and the map empty. An empty map is
    /// left as it is.
    public func clear(_ drops: EntryDrops<K, V> = .none) throws(Panic) {
        if table.items == 0 { return }
        let dropped = entries
        table.clearNoDrop()
        for entry in dropped { try drops.dropPair(entry.key, entry.value) }
    }

    /// The drop of a map a panic leaves behind, by what it was made with.
    func drop(_ dropState: ((S) throws(Panic) -> Void)?, _ drops: EntryDrops<K, V>) throws(Panic) {
        try drop(
            { (held: S) throws(Panic) in try dropState?(held) },
            { (key: K) throws(Panic) in try drops.dropKey(key) },
            { (value: V) throws(Panic) in try drops.dropValue(value) })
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

    /// The map turned into an iterator of its entries, its state dropped by `dropState` once the
    /// iterator is made, as hashbrown's `into_iter` lets go of it.
    public func intoIter(droppingState dropState: (S) throws(Panic) -> Void) throws(Panic) -> Listed<(K, V)> {
        let entries = intoIter()
        try dropState(state)
        return entries
    }

    /// Takes every entry out, in the order the map iterates; the map keeps its room.
    public func drain() -> TableDrain<(K, V)> {
        drained { (entry: (key: K, value: V)) in (entry.key, entry.value) }
    }

    /// Takes every entry out as what `item` makes of it, emptying the table, which a drain that
    /// panics as it drops leaves with no buckets.
    func drained<Item>(_ item: ((key: K, value: V)) -> Item) -> TableDrain<Item> {
        let taken = entries.map(item)
        table.clearNoDrop()
        return TableDrain(taken) { () in self.table.adopt(RawTable.empty(self.table.group, self.table.itemSize)) }
    }

    /// Removes the entries `keep` says not to keep, in the order the map iterates, dropping each
    /// once it is out; a panic of `keep` or of a destructor stops it there.
    public func retain(
        _ keep: (K, MutRef<V>) throws(Panic) -> Swift.Bool, _ drops: EntryDrops<K, V> = .none
    ) throws(Panic) {
        for index in table.fullIndices() where !(try keep(table.item(index).key, place(index))) {
            let removed = table.erase(index)
            try drops.dropPair(removed.key, removed.value)
        }
    }

    /// `retain` of values that are objects, which a `&mut` of is the object.
    public func retainObjects(
        _ keep: (K, V) throws(Panic) -> Swift.Bool, _ drops: EntryDrops<K, V> = .none
    ) throws(Panic) {
        for index in table.fullIndices() {
            let entry = table.item(index)
            if !(try keep(entry.key, entry.value)) {
                table.erase(index)
                try drops.dropPair(entry.key, entry.value)
            }
        }
    }

    /// Reserves for what `items` holds, as `extend` does: all of its hint into an empty map, half
    /// otherwise; then inserts each by a `for_each`, dropping the value an equal key held. The
    /// iterator is dropped once it is done, and as a panic unwinds.
    public func extend(_ items: Iter<(K, V)>, _ drops: EntryDrops<K, V> = .none) throws(Panic) {
        try items.owning { () throws(Panic) in
            let (hint, _) = try items.sizeHint()
            try reserve(isEmpty ? hint : hint / 2 + hint % 2, drops)
            try items.forEach { (entry: (K, V)) throws(Panic) in
                if let replaced = try insert(entry.0, entry.1, drops) { try drops.dropValue(replaced) }
            }
        }
        try items.drop()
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

/// `HashMap<K, V, S>`: its entries in hashbrown's table, so a map iterates in the order its
/// hashes give, or in the order they were inserted where `S` is `RandomState`, whose hashes no
/// program sees, and grows when Rust's does. Each operation hashes the key it is given once, with
/// a hasher the state makes, and compares it with stored keys in the order Rust's does. The map
/// is made with how its keys hash and compare, as only some of Rust's methods are handed them.
public final class HashMap<MapKey, Payload, Hasher> {
    public internal(set) var state: Hasher
    /// The hash of a key, by a hasher `state` makes.
    var hashOf: (MapKey) throws(Panic) -> UInt64
    /// `PartialEq::eq` of two keys.
    var keyEq: (MapKey, MapKey, Location) throws(Panic) -> Swift.Bool
    var table: RawTable<(key: MapKey, value: Payload)>
    /// Where the map is a view of another's place (`placed`): what makes each of its changes that
    /// map's too, however the change ends. Any other map holds none, and a change of it costs only
    /// the test of this (`Placing.swift`).
    let placing: Placing<HashMap<MapKey, Payload, Hasher>>?
    /// Where the map is the source of views: what makes each hold its entries again.
    var viewers: Viewers? = nil
    /// Whether a view took another map's state and hashers since its place last took its changes.
    var rehashed = false
    init(
        _ state: Hasher, _ hashOf: @escaping (MapKey) throws(Panic) -> UInt64,
        _ keyEq: @escaping (MapKey, MapKey, Location) throws(Panic) -> Swift.Bool, _ table: RawTable<(key: MapKey, value: Payload)>,
        placing: Placing<HashMap<MapKey, Payload, Hasher>>? = nil
    ) {
        self.state = state
        self.hashOf = hashOf
        self.keyEq = keyEq
        self.table = table
        self.placing = placing
    }

    /// A map of `state`, with room for `capacity` entries of `size` bytes.
    public static func with<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        state: Hasher, capacity: Swift.UInt, _ hashing: Hashing.Type, _ comparing: Comparing.Type,
        _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<MapKey, Payload, Hasher>
    where Hashing.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey, Building.Value == Hasher {
        HashMap(
            state,
            { (key: MapKey) throws(Panic) -> UInt64 in try Building.hashOne(state, key, Hashing.self) },
            { (key: MapKey, other: MapKey, location: Location) throws(Panic) -> Swift.Bool in
                try Comparing.eq(key, other, at: location)
            },
            try RawTable.withCapacity(
                try counted(capacity), group, size, inInsertionOrder: Hasher.self == RandomState.self))
    }
    /// `HashMap::with_hasher`.
    public static func withHasher<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        _ state: Hasher, _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ building: Building.Type,
        _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<MapKey, Payload, Hasher>
    where Hashing.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey, Building.Value == Hasher {
        try with(state: state, capacity: 0, hashing, comparing, building, size, group)
    }

    /// `HashMap::with_capacity_and_hasher`.
    public static func withCapacityAndHasher<
        Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ capacity: Swift.UInt, _ state: Hasher, _ hashing: Hashing.Type, _ comparing: Comparing.Type,
        _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashMap<MapKey, Payload, Hasher>
    where Hashing.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey, Building.Value == Hasher {
        try with(state: state, capacity: capacity, hashing, comparing, building, size, group)
    }

    /// A map of the state `state` makes that holds each of `items`, inserted in turn:
    /// `FromIterator`, and `From` of an array, which makes the state once it holds the iterator.
    /// A panic drops the iterator, then the map, its state by `dropState` and its entries by
    /// `drops`, as they unwind out of `from_iter`.
    public static func gathered<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        _ items: Iter<(MapKey, Payload)>, _ state: () throws(Panic) -> Hasher, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup,
        _ drops: EntryDrops<MapKey, Payload> = .none, _ dropState: ((Hasher) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> HashMap<MapKey, Payload, Hasher>
    where Hashing.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey, Building.Value == Hasher {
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

    func rehash(_ entry: (key: MapKey, value: Payload)) throws(Panic) -> UInt64 {
        try hashOf(entry.key)
    }

    /// What drops an entry the table drops itself, where `drops` drops anything.
    func entryDrop(_ drops: EntryDrops<MapKey, Payload>) -> (((key: MapKey, value: Payload)) throws(Panic) -> Void)? {
        if drops.key == nil && drops.value == nil { return nil }
        return { (entry: (key: MapKey, value: Payload)) throws(Panic) in try drops.dropPair(entry.key, entry.value) }
    }

    public var len: Swift.UInt { Swift.UInt(table.items) }

    public var isEmpty: Swift.Bool { table.items == 0 }

    public var capacity: Swift.UInt { Swift.UInt(table.capacity) }

    /// The bucket of the entry of `key`, which an empty map does not hash for (`get`).
    func located(_ key: MapKey) throws(Panic) -> Swift.Int? {
        if table.items == 0 { return nil }
        return try table.find(try hashOf(key)) { (entry: (key: MapKey, value: Payload)) throws(Panic) in
            try keyEq(key, entry.key, StdLocations.current.collections.hashMapEquivalentKey)
        }
    }

    func locatedBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> Swift.Int?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        if table.items == 0 { return nil }
        let hash = try Building.hashOne(state, key, hashing)
        return try table.find(hash) { (entry: (key: MapKey, value: Payload)) throws(Panic) in
            try Comparing.eq(
                key, try Borrowing.borrow(entry.key),
                at: StdLocations.current.collections.hashMapEquivalentKey)
        }
    }

    func place(_ index: Swift.Int) -> MutRef<Payload> {
        valuePlace(table, index, changed)
    }


    /// The entry of `key`: the key is hashed and searched for, each stored key asked whether it
    /// is `key` (`rustc_entry`), and a vacant entry makes room for one more. An occupied entry
    /// drops `key` before it is made, and a panic drops it as it unwinds.
    public func entry(_ key: MapKey, _ drops: EntryDrops<MapKey, Payload> = .none) throws(Panic) -> HashEntry<MapKey, Payload> {
        defer { wrote() }
        let hash: UInt64
        let found: Swift.Int?
        do {
            hash = try hashOf(key)
            found = try table.find(hash) { (entry: (key: MapKey, value: Payload)) throws(Panic) in
                try keyEq(entry.key, key, StdLocations.current.collections.hashMapEquivalentKey)
            }
            if found == nil { try table.reserve(1, rehash, entryDrop(drops)) }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try drops.dropKey(key) }
            throw panic
        }
        if found != nil { try drops.dropKey(key) }
        return HashEntry(table, key, hash, found, changed)
    }

    /// Inserts the pair, or replaces the value of an equal key, which keeps its key and drops
    /// `key`. The key is hashed, the map makes room, and then the key is compared; a panic in any
    /// of them drops the value, then the key, the parameters of the frame it unwinds.
    public func insert(_ key: MapKey, _ value: Payload, _ drops: EntryDrops<MapKey, Payload> = .none) throws(Panic) -> Payload? {
        defer { wrote() }
        let hash: UInt64
        let placed: (found: Swift.Bool, index: Swift.Int)
        do {
            hash = try hashOf(key)
            try table.reserve(1, rehash, entryDrop(drops))
            placed = try table.findOrInsertIndex(hash) { (entry: (key: MapKey, value: Payload)) throws(Panic) in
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

    public func get(_ key: MapKey) throws(Panic) -> Payload? {
        try located(key).map { (index: Swift.Int) in table.item(index).value }
    }

    public func getBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> Payload?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building)
            .map { (index: Swift.Int) in table.item(index).value }
    }

    public func getKeyValueBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> (MapKey, Payload)?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building).map { (index: Swift.Int) in
            let entry = table.item(index)
            return (entry.key, entry.value)
        }
    }

    public func getMutBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> MutRef<Payload>?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building).map(place)
    }

    public func containsKeyBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building) != nil
    }

    public func getKeyValue(_ key: MapKey) throws(Panic) -> (MapKey, Payload)? {
        try located(key).map { (index: Swift.Int) in
            let entry = table.item(index)
            return (entry.key, entry.value)
        }
    }

    public func getMut(_ key: MapKey) throws(Panic) -> MutRef<Payload>? {
        try located(key).map(place)
    }

    public func containsKey(_ key: MapKey) throws(Panic) -> Swift.Bool {
        try located(key) != nil
    }

    /// `Index`: the value of `key`, which there must be.
    /// `Index` by a key the map's keys borrow as, which there must be.
    public func indexBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, at location: Location
    ) throws(Panic) -> Payload
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        guard let index = try locatedBorrowed(key, borrowing, hashing, comparing, building) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return table.item(index).value
    }

    public func index(_ key: MapKey, at location: Location) throws(Panic) -> Payload {
        guard let index = try located(key) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return table.item(index).value
    }

    /// Removes the entry of `key`, which even an empty map hashes for, and gives it back.
    public func removeEntry(_ key: MapKey) throws(Panic) -> (MapKey, Payload)? {
        defer { wrote() }
        let hash = try hashOf(key)
        let found = try table.find(hash) { (entry: (key: MapKey, value: Payload)) throws(Panic) in
            try keyEq(key, entry.key, StdLocations.current.collections.hashMapEquivalentKey)
        }
        return found.map { (index: Swift.Int) in
            let entry = table.erase(index)
            return (entry.key, entry.value)
        }
    }

    public func removeEntryBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> (MapKey, Payload)?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        defer { wrote() }
        let hash = try Building.hashOne(state, key, hashing)
        let found = try table.find(hash) { (entry: (key: MapKey, value: Payload)) throws(Panic) in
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
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type,
        _ drops: EntryDrops<MapKey, Payload> = .none
    ) throws(Panic) -> Payload?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        guard let entry = try removeEntryBorrowed(key, borrowing, hashing, comparing, building)
        else { return nil }
        try drops.dropKey(entry.0)
        return entry.1
    }

    /// Removes the entry of `key`, dropping the key it held, and gives back its value.
    public func remove(_ key: MapKey, _ drops: EntryDrops<MapKey, Payload> = .none) throws(Panic) -> Payload? {
        guard let entry = try removeEntry(key) else { return nil }
        try drops.dropKey(entry.0)
        return entry.1
    }

    /// Makes room for `additional` more entries, hashing every key again when entries move.
    public func reserve(_ additional: Swift.UInt, _ drops: EntryDrops<MapKey, Payload> = .none) throws(Panic) {
        defer { wrote() }
        try table.reserve(additional, rehash, entryDrop(drops))
    }

    public func shrinkTo(_ minimum: Swift.UInt) throws(Panic) {
        defer { wrote() }
        try table.shrink(to: Swift.Int(clamping: minimum), rehash)
    }

    public func shrinkToFit() throws(Panic) {
        defer { wrote() }
        try table.shrink(to: 0, rehash)
    }

    /// Empties the map, which keeps its room, dropping each entry in the order the map iterates.
    /// A destructor that panics leaves the rest undropped, and the map empty. An empty map is
    /// left as it is.
    public func clear(_ drops: EntryDrops<MapKey, Payload> = .none) throws(Panic) {
        defer { wrote() }
        if table.items == 0 { return }
        let dropped = entries
        table.clearNoDrop()
        for entry in dropped { try drops.dropPair(entry.key, entry.value) }
    }

    /// The drop of a map a panic leaves behind, by what it was made with.
    func drop(_ dropState: ((Hasher) throws(Panic) -> Void)?, _ drops: EntryDrops<MapKey, Payload>) throws(Panic) {
        try drop(
            { (held: Hasher) throws(Panic) in try dropState?(held) },
            { (key: MapKey) throws(Panic) in try drops.dropKey(key) },
            { (value: Payload) throws(Panic) in try drops.dropValue(value) })
    }

    /// The drop of the map, as hashbrown's: the state, then each entry in the order the map
    /// iterates, its key then its value; a panic leaves the entries after it undropped.
    public func drop(
        _ dropState: (Hasher) throws(Panic) -> Void, _ dropKey: (MapKey) throws(Panic) -> Void,
        _ dropValue: (Payload) throws(Panic) -> Void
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
    var entries: [(key: MapKey, value: Payload)] {
        table.fullIndices().map(table.item)
    }

    public func keys() -> Listed<MapKey> {
        Listed(entries.map { (entry: (key: MapKey, value: Payload)) in entry.key })
    }

    public func values() -> Listed<Payload> {
        Listed(entries.map { (entry: (key: MapKey, value: Payload)) in entry.value })
    }

    public func valuesMut() -> Listed<MutRef<Payload>> {
        Listed(table.fullIndices().map(place))
    }

    public func iter() -> Listed<(MapKey, Payload)> {
        Listed(entries.map { (entry: (key: MapKey, value: Payload)) in (entry.key, entry.value) })
    }

    public func iterMut() -> Listed<(MapKey, MutRef<Payload>)> {
        Listed(table.fullIndices().map { (index: Swift.Int) in (table.item(index).key, place(index)) })
    }

    /// The map turned into an iterator of its entries.
    public func intoIter() -> Listed<(MapKey, Payload)> {
        iter()
    }

    /// The map turned into an iterator of its entries, its state dropped by `dropState` once the
    /// iterator is made, as hashbrown's `into_iter` lets go of it.
    public func intoIter(droppingState dropState: (Hasher) throws(Panic) -> Void) throws(Panic) -> Listed<(MapKey, Payload)> {
        let entries = intoIter()
        try dropState(state)
        return entries
    }

    /// Takes every entry out, in the order the map iterates; the map keeps its room.
    public func drain() -> TableDrain<(MapKey, Payload)> {
        drained { (entry: (key: MapKey, value: Payload)) in (entry.key, entry.value) }
    }

    /// Takes every entry out as what `item` makes of it, emptying the table, which a drain that
    /// panics as it drops leaves with no buckets.
    func drained<Item>(_ item: ((key: MapKey, value: Payload)) -> Item) -> TableDrain<Item> {
        defer { wrote() }
        let taken = entries.map(item)
        table.clearNoDrop()
        return TableDrain(taken) { () in
            self.table.forsake()
            self.wrote()
        }
    }

    /// Removes the entries `keep` says not to keep, in the order the map iterates, dropping each
    /// once it is out; a panic of `keep` or of a destructor stops it there.
    public func retain(
        _ keep: (MapKey, MutRef<Payload>) throws(Panic) -> Swift.Bool, _ drops: EntryDrops<MapKey, Payload> = .none
    ) throws(Panic) {
        defer { wrote() }
        for index in table.fullIndices() where !(try keep(table.item(index).key, place(index))) {
            let removed = table.erase(index)
            try drops.dropPair(removed.key, removed.value)
        }
    }

    /// `retain` of values that are objects, which a `&mut` of is the object.
    public func retainObjects(
        _ keep: (MapKey, Payload) throws(Panic) -> Swift.Bool, _ drops: EntryDrops<MapKey, Payload> = .none
    ) throws(Panic) {
        defer { wrote() }
        for index in table.fullIndices() {
            let entry = table.item(index)
            if !(try keep(entry.key, entry.value)) {
                table.erase(index)
                try drops.dropPair(entry.key, entry.value)
            }
        }
    }
}

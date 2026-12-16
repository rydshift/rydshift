/// `HashSet<T, S>`: a map of its values to nothing, as Rust's is.
public final class HashSet<Held, Hasher> {
    let map: HashMap<Held, (), Hasher>

    init(_ map: HashMap<Held, (), Hasher>) {
        self.map = map
    }

    public static func withHasher<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        _ state: Hasher, _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ building: Building.Type,
        _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashSet<Held, Hasher>
    where Hashing.Value == Held, Comparing.Value == Held, Comparing.Other == Held, Building.Value == Hasher {
        HashSet(try .withHasher(state, hashing, comparing, building, size, group))
    }

    public static func withCapacityAndHasher<
        Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ capacity: Swift.UInt, _ state: Hasher, _ hashing: Hashing.Type, _ comparing: Comparing.Type,
        _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashSet<Held, Hasher>
    where Hashing.Value == Held, Comparing.Value == Held, Comparing.Other == Held, Building.Value == Hasher {
        HashSet(try .withCapacityAndHasher(capacity, state, hashing, comparing, building, size, group))
    }

    /// `mem::replace` of the set a `&mut` is, and an assignment through one.
    public func replace(with other: HashSet<Held, Hasher>) -> HashSet<Held, Hasher> {
        HashSet(map.replace(with: other.map))
    }

    /// `mem::swap` of two sets.
    public func swap(with other: HashSet<Held, Hasher>) {
        if self === other { return }
        map.swap(with: other.map)
    }

    /// A set of the state `state` makes that holds each of `values`, inserted in turn, as a map's
    /// `gathered` makes one: a panic drops the iterator, then the set.
    public static func gathered<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        _ values: Iter<Held>, _ state: () throws(Panic) -> Hasher, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, _ size: Swift.Int?, _ group: TableGroup,
        _ drops: EntryDrops<Held, ()> = .none, _ dropState: ((Hasher) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> HashSet<Held, Hasher>
    where Hashing.Value == Held, Comparing.Value == Held, Comparing.Other == Held, Building.Value == Hasher {
        let set = try values.owning { () throws(Panic) in
            try withHasher(try state(), hashing, comparing, building, size, group)
        }
        do {
            try set.extend(values, drops)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try set.map.drop(dropState, drops) }
            throw panic
        }
        return set
    }

    public var state: Hasher { map.state }
    public var len: Swift.UInt { map.len }
    public var isEmpty: Swift.Bool { map.isEmpty }
    public var capacity: Swift.UInt { map.capacity }

    /// Whether the value was not in the set; an equal one there keeps its place, and the value
    /// is dropped.
    public func insert(_ value: Held, _ drops: EntryDrops<Held, ()> = .none) throws(Panic) -> Swift.Bool {
        try map.insert(value, (), drops) == nil
    }

    public func contains(_ value: Held) throws(Panic) -> Swift.Bool {
        try map.containsKey(value)
    }

    public func containsBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ value: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == Held, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try map.containsKeyBorrowed(value, borrowing, hashing, comparing, building)
    }

    public func get(_ value: Held) throws(Panic) -> Held? {
        try map.getKeyValue(value).map { (entry: (Held, ())) in entry.0 }
    }

    public func getBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ value: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type
    ) throws(Panic) -> Held?
    where Borrowing.Value == Held, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try map.getKeyValueBorrowed(value, borrowing, hashing, comparing, building)
            .map { (entry: (Held, ())) in entry.0 }
    }

    /// Whether the value was in the set, which drops the one it held.
    public func remove(_ value: Held, _ drops: EntryDrops<Held, ()> = .none) throws(Panic) -> Swift.Bool {
        try map.remove(value, drops) != nil
    }

    public func removeBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ value: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type,
        _ drops: EntryDrops<Held, ()> = .none
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == Held, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try map.removeBorrowed(value, borrowing, hashing, comparing, building, drops) != nil
    }

    public func take(_ value: Held) throws(Panic) -> Held? {
        try map.removeEntry(value).map { (entry: (Held, ())) in entry.0 }
    }

    public func reserve(_ additional: Swift.UInt, _ drops: EntryDrops<Held, ()> = .none) throws(Panic) {
        try map.reserve(additional, drops)
    }

    public func shrinkTo(_ minimum: Swift.UInt) throws(Panic) { try map.shrinkTo(minimum) }
    public func shrinkToFit() throws(Panic) { try map.shrinkToFit() }
    public func clear(_ drops: EntryDrops<Held, ()> = .none) throws(Panic) { try map.clear(drops) }

    /// The drop of the set: its map's, of which each element is a key.
    public func drop(_ dropState: (Hasher) throws(Panic) -> Void, _ dropElement: (Held) throws(Panic) -> Void)
        throws(Panic)
    {
        try map.drop(dropState, dropElement) { (_: ()) in }
    }

    public func iter() -> Listed<Held> { map.keys() }
    public func intoIter() -> Listed<Held> { map.keys() }

    /// The set turned into an iterator of its values, its state dropped once it is made.
    public func intoIter(droppingState dropState: (Hasher) throws(Panic) -> Void) throws(Panic) -> Listed<Held> {
        let values = intoIter()
        try dropState(map.state)
        return values
    }

    public func drain() -> TableDrain<Held> {
        map.drained { (entry: (key: Held, value: ())) in entry.key }
    }

    public func retain(_ keep: (Held) throws(Panic) -> Swift.Bool, _ drops: EntryDrops<Held, ()> = .none) throws(Panic) {
        try map.retain({ (value: Held, _: MutRef<()>) throws(Panic) in try keep(value) }, drops)
    }

    /// The map's `extend` of each value: the iterator dropped once it is done, and as a panic
    /// unwinds.
    public func extend(_ values: Iter<Held>, _ drops: EntryDrops<Held, ()> = .none) throws(Panic) {
        try values.owning { () throws(Panic) in
            // Rust's extends its map by a `map` of the values, whose hint and fold reach theirs.
            let (hint, _) = try values.sizeHint(at: StdLocations.current.iterators.mapSizeHintSizeHint)
            try map.reserve(isEmpty ? hint : hint / 2 + hint % 2, drops)
            try values.fold((), at: StdLocations.current.iterators.mapFoldFold) { (_: Void, value: Held) throws(Panic) in _ = try map.insert(value, (), drops) }
        }
        try values.drop()
    }

    /// `extend_reserve`: its map's.
    public func extendReserve(_ additional: Swift.UInt, _ drops: EntryDrops<Held, ()> = .none) throws(Panic) {
        try map.extendReserve(additional, drops)
    }

    /// The values not in `other`, each asked of it as the iterator reaches it.
    public func difference(_ other: HashSet<Held, Hasher>) -> FilterIter<Held> {
        FilterIter(iter()) { (value: Held) throws(Panic) in !(try other.contains(value)) }
    }

    public func symmetricDifference(_ other: HashSet<Held, Hasher>) -> ChainIter<Held> {
        ChainIter(difference(other), other.difference(self))
    }

    /// The values of the smaller set that the other holds.
    public func intersection(_ other: HashSet<Held, Hasher>) -> FilterIter<Held> {
        let (iterated, asked) = len <= other.len ? (self, other) : (other, self)
        return FilterIter(iterated.iter()) { (value: Held) throws(Panic) in try asked.contains(value) }
    }

    /// The values of the larger set, then those of the smaller it does not hold.
    public func union(_ other: HashSet<Held, Hasher>) -> ChainIter<Held> {
        len >= other.len ? ChainIter(iter(), other.difference(self)) : ChainIter(other.iter(), difference(other))
    }

    public func isDisjoint(_ other: HashSet<Held, Hasher>) throws(Panic) -> Swift.Bool {
        let (iterated, asked) = len <= other.len ? (self, other) : (other, self)
        for value in iterated.map.entries where try asked.contains(value.key) { return false }
        return true
    }

    public func isSubset(_ other: HashSet<Held, Hasher>) throws(Panic) -> Swift.Bool {
        if len > other.len { return false }
        for value in map.entries where !(try other.contains(value.key)) { return false }
        return true
    }

    public func isSuperset(_ other: HashSet<Held, Hasher>) throws(Panic) -> Swift.Bool {
        try other.isSubset(self)
    }
}

extension HashSet where Hasher == RandomState {
    public static func new<Hashing: HashWitness, Comparing: PartialEqWitness>(
        _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ size: Swift.Int?, _ group: TableGroup
    ) throws(Panic) -> HashSet<Held, RandomState>
    where Hashing.Value == Held, Comparing.Value == Held, Comparing.Other == Held {
        HashSet(try .new(hashing, comparing, size, group))
    }

    public static func withCapacity<Hashing: HashWitness, Comparing: PartialEqWitness>(
        _ capacity: Swift.UInt, _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ size: Swift.Int?,
        _ group: TableGroup
    ) throws(Panic) -> HashSet<Held, RandomState>
    where Hashing.Value == Held, Comparing.Value == Held, Comparing.Other == Held {
        HashSet(try .withCapacity(capacity, hashing, comparing, size, group))
    }
}

extension HashSet {
    /// Each value in the order the set iterates, as `debug_set` writes them.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = HashSet<Held, Hasher>

        public static func fmt(_ value: HashSet<Held, Hasher>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let set = try DebugList(formatter, open: "{", close: "}", entries: StdLocations.current.iterators.debugSetEntriesNext)
            for entry in value.map.entries {
                try set.entry(DynDebug { (inner) throws(Panic) -> FmtResult in try Element.fmt(entry.key, inner) })
            }
            return try set.finish()
        }
    }

    /// Equal where both hold as many values and the other holds each of this one's.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = HashSet<Held, Hasher>
        public typealias Other = HashSet<Held, Hasher>

        public static func eq(_ value: HashSet<Held, Hasher>, _ other: HashSet<Held, Hasher>, at location: Location) throws(Panic) -> Swift.Bool {
            if value.len != other.len { return false }
            return try value.isSubset(other)
        }
    }

    public enum Clone<Element: CloneWitness, State: CloneWitness>: CloneWitness
    where Element.Value == Held, State.Value == Hasher {
        public typealias Value = HashSet<Held, Hasher>

        public static func clone(_ value: HashSet<Held, Hasher>, at location: Location) throws(Panic) -> HashSet<Held, Hasher> {
            HashSet(try HashMap<Held, (), Hasher>.Clone<Element, Copied<()>, State>.clone(
                value.map, at: StdLocations.current.collections.hashMapCloneEntry))
        }

        public static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic) {
            try value.map.clonedFrom(source.map, Element.self, Copied<()>.self, State.self, .none)
        }
    }

    /// `HashSet::default`: an empty set of the state `Making` makes, as `with_hasher` makes one.
    public enum Default<
        Making: DefaultWitness, Hashing: HashWitness, Comparing: PartialEqWitness,
        Building: BuildHasherWitness, Group: TableGroupKind, Items: TableItemsKind
    >: DefaultWitness
    where
        Making.Value == Hasher, Hashing.Value == Held, Comparing.Value == Held, Comparing.Other == Held,
        Building.Value == Hasher
    {
        public typealias Value = HashSet<Held, Hasher>

        public static func `default`() throws(Panic) -> HashSet<Held, Hasher> {
            try HashSet<Held, Hasher>.withHasher(
                try Making.default(), Hashing.self, Comparing.self, Building.self, Items.itemSize,
                Group.group)
        }
    }
}

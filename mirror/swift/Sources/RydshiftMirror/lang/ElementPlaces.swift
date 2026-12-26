// Where the elements a vector, a deque, a hash table or a B-tree node keeps lie, where the program
// reads the addresses of references to them: in storage of their own, reserved as large as Rust's
// allocation of them, so no other place's address falls in it, and reserved again once they
// outgrow it, as Rust's elements move when the buffer grows. Elements of no size lie at their
// alignment, as Rust's dangling buffer does.

/// The layout of a row of elements: each `size` bytes, at `align`.
public struct ElementRow: Sendable {
    public let size: Swift.UInt
    public let align: Swift.UInt

    @inlinable public init(_ size: Swift.UInt, _ align: Swift.UInt) {
        self.size = size
        self.align = align
    }

    /// The row of elements laid out as `layout`.
    @inlinable public init(_ layout: RustLayout) {
        self.init(Swift.UInt(layout.size), Swift.UInt(layout.align))
    }

    /// Where the element `index` of a buffer `lying` lies.
    func element(_ lying: ElementLying, _ index: Swift.Int, of slots: Swift.Int) -> PlaceAddress {
        guard size > 0, slots > 0 else { return PlaceAddress(lying, dangling: align) }
        return lying.address(Swift.Int(size) &* slots).at(Swift.UInt(index) &* size)
    }
}

/// The storage the elements of one buffer lie in.
public final class ElementLying {
    var lying: PlaceAddress?
    var spanned = 0

    public init() {}

    /// Where the first of `bytes` bytes of elements lies.
    func address(_ bytes: Swift.Int) -> PlaceAddress {
        if let lying, bytes <= spanned { return lying }
        let reserved = RawPointers.storage(Swift.max(bytes, 1))
        lying = reserved
        spanned = bytes
        return reserved
    }
}

extension RawPointers {
    /// The place of a part of a pair whose references keep where they lie: the reference.
    @inlinable public static func keptPart<Part>(_ place: MutRef<Part>) -> MutRef<Part> { place }

    /// The place of a part of a pair whose references are read as values: the value.
    @inlinable public static func valuePart<Part>(_ place: MutRef<Part>) -> Part { place.value }
}

extension Vec {
    /// Where the element `index` lies, as a buffer of its capacity of `row`s.
    func elementPlace(_ index: Swift.Int, _ row: ElementRow) -> PlaceAddress {
        let slots = Swift.max(Swift.Int(storedCap ?? Swift.UInt(storedElements.count)), storedElements.count)
        return row.element(elementsLying, index, of: slots)
    }

    /// A `&[T]` or `&mut [T]` of its elements that places a reference to each where it lies.
    public func laidOut(_ row: ElementRow) -> MutSlice<Held> {
        MutSlice(vector: self).laidOut(row)
    }
}

extension VecDeque {
    /// Where the element in the slot `slot` of the ring lies.
    func slotPlace(_ slot: Swift.Int, _ row: ElementRow) -> PlaceAddress {
        if zeroSized { return PlaceAddress(elementsLying, dangling: row.align) }
        return row.element(elementsLying, slot, of: storedRing.count)
    }

    /// The place of the element `index` from the front, where it lies.
    func placedElement(_ index: Swift.Int, _ row: ElementRow) -> MutRef<Held> {
        place(index).placed(at: slotPlace(slot(index), row))
    }

    /// `get` and `get_mut`, of the place where the element lies.
    public func getPlaced(_ index: Swift.UInt, _ row: ElementRow) -> MutRef<Held>? {
        index < count ? placedElement(Swift.Int(index), row) : nil
    }

    /// `Index` and `IndexMut`, of the place where the element lies, which there must be.
    public func indexPlaced(_ index: Swift.UInt, _ row: ElementRow, at location: Location) throws(Panic) -> MutRef<Held> {
        guard let place = getPlaced(index, row) else {
            try Panics.raise("out of bounds access", at: location)
        }
        return place
    }

    /// `front` and `front_mut`, of the place where the element lies.
    public func frontPlaced(_ row: ElementRow) -> MutRef<Held>? { getPlaced(0, row) }

    /// `back` and `back_mut`, of the place where the element lies.
    public func backPlaced(_ row: ElementRow) -> MutRef<Held>? {
        count > 0 ? placedElement(count - 1, row) : nil
    }

    /// `iter` and `iter_mut`, of the place of each element where it lies.
    public func iterPlaced(_ row: ElementRow) -> Elements<MutRef<Held>> {
        dequeIterator((0..<count).map { (index: Swift.Int) in placedElement(index, row) }, 0, count)
    }
}

/// How a hash table's entries are laid out: each `size` bytes at `align`, its key `key` bytes into
/// it and its value `value`.
public struct EntryRow {
    public let size: Swift.UInt
    public let align: Swift.UInt
    public let key: Swift.UInt
    public let value: Swift.UInt

    @inlinable public init(_ size: Swift.UInt, _ align: Swift.UInt, _ key: Swift.UInt, _ value: Swift.UInt) {
        self.size = size
        self.align = align
        self.key = key
        self.value = value
    }
}

extension RawTable {
    /// Where the entry in `bucket` lies: below the control bytes, the last bucket first, as
    /// hashbrown keeps them.
    func entryPlace(_ bucket: Swift.Int, _ row: EntryRow) -> PlaceAddress {
        let buckets = slots.count
        guard row.size > 0, buckets > 0 else { return PlaceAddress(elementsLying, dangling: row.align) }
        return elementsLying.address(Swift.Int(row.size) &* buckets)
            .at(Swift.UInt(buckets - 1 - bucket) &* row.size)
    }
}

extension HashMap {
    /// The place of the key of the entry in `bucket`, where it lies.
    func rowKeyPlace(_ bucket: Swift.Int, _ row: EntryRow) -> MutRef<MapKey> {
        let entry = table.item(bucket)
        return RawPointers.fixed(entry.key, at: table.entryPlace(bucket, row).at(row.key))
    }

    /// The place of the value of the entry in `bucket`, where it lies.
    func rowValuePlace(_ bucket: Swift.Int, _ row: EntryRow) -> MutRef<Payload> {
        place(bucket).placed(at: table.entryPlace(bucket, row).at(row.value))
    }

    /// `get` and `get_mut`, of the place where the value lies.
    public func getPlaced(_ key: MapKey, _ row: EntryRow) throws(Panic) -> MutRef<Payload>? {
        try located(key).map { (bucket: Swift.Int) in rowValuePlace(bucket, row) }
    }

    /// `get`, of a key the map's keys borrow as, of the place where the value lies.
    public func getPlacedBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, _ row: EntryRow
    ) throws(Panic) -> MutRef<Payload>?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building)
            .map { (bucket: Swift.Int) in rowValuePlace(bucket, row) }
    }

    /// `Index`, of the place where the value of `key` lies, which there must be.
    public func indexPlaced(_ key: MapKey, _ row: EntryRow, at location: Location) throws(Panic) -> MutRef<Payload> {
        guard let place = try getPlaced(key, row) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return place
    }

    /// `get_key_value`, of a key the map's keys borrow as, its key and value as `keyPart` and
    /// `valuePart` make it of its place.
    public func getKeyValuePlacedBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness, KeyPart, ValuePart
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, _ row: EntryRow,
        _ keyPart: (MutRef<MapKey>) -> KeyPart, _ valuePart: (MutRef<Payload>) -> ValuePart
    ) throws(Panic) -> (KeyPart, ValuePart)?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try locatedBorrowed(key, borrowing, hashing, comparing, building).map { (bucket: Swift.Int) in
            (keyPart(rowKeyPlace(bucket, row)), valuePart(rowValuePlace(bucket, row)))
        }
    }

    /// `Index` by a key the map's keys borrow as, of the place where the value lies.
    public func indexBorrowedPlaced<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, _ row: EntryRow, at location: Location
    ) throws(Panic) -> MutRef<Payload>
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        guard let place = try getPlacedBorrowed(key, borrowing, hashing, comparing, building, row) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return place
    }

    /// `keys`, of the place of each key.
    public func keysPlaced(_ row: EntryRow) -> Listed<MutRef<MapKey>> {
        Listed(table.fullIndices().map { (bucket: Swift.Int) in rowKeyPlace(bucket, row) })
    }

    /// `values` and `values_mut`, of the place of each value.
    public func valuesPlaced(_ row: EntryRow) -> Listed<MutRef<Payload>> {
        Listed(table.fullIndices().map { (bucket: Swift.Int) in rowValuePlace(bucket, row) })
    }

    /// `iter` and `iter_mut`, each key and value as `keyPart` and `valuePart` make it of its place.
    public func iterPlaced<KeyPart, ValuePart>(
        _ row: EntryRow, _ keyPart: (MutRef<MapKey>) -> KeyPart, _ valuePart: (MutRef<Payload>) -> ValuePart
    ) -> Listed<(KeyPart, ValuePart)> {
        Listed(table.fullIndices().map { (bucket: Swift.Int) in
            (keyPart(rowKeyPlace(bucket, row)), valuePart(rowValuePlace(bucket, row)))
        })
    }
}

extension HashSet {
    /// `get`, of the place where the element lies.
    public func getPlaced(_ value: Held, _ row: EntryRow) throws(Panic) -> MutRef<Held>? {
        try map.located(value).map { (bucket: Swift.Int) in map.rowKeyPlace(bucket, row) }
    }

    /// `get`, of a value the set's elements borrow as, of the place where the element lies.
    public func getPlacedBorrowed<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ value: Query, _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, _ row: EntryRow
    ) throws(Panic) -> MutRef<Held>?
    where Borrowing.Value == Held, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try map.locatedBorrowed(value, borrowing, hashing, comparing, building)
            .map { (bucket: Swift.Int) in map.rowKeyPlace(bucket, row) }
    }

    /// `iter`, of the place of each element.
    public func iterPlaced(_ row: EntryRow) -> Listed<MutRef<Held>> { map.keysPlaced(row) }
}

/// How a B-tree's nodes are laid out: each `node` bytes, its keys of `key` bytes in a row from
/// `keys` and its values of `value` bytes from `values`.
public struct NodeRow {
    public let node: Swift.UInt
    public let key: Swift.UInt
    public let value: Swift.UInt
    public let keys: Swift.UInt
    public let values: Swift.UInt

    @inlinable public init(
        node: Swift.UInt, key: Swift.UInt, value: Swift.UInt, keys: Swift.UInt, values: Swift.UInt
    ) {
        self.node = node
        self.key = key
        self.value = value
        self.keys = keys
        self.values = values
    }
}

extension BTreeMap {
    /// Where the node of `kv` lies.
    func nodePlace(_ kv: TreeHandle<MapKey, Payload>, _ row: NodeRow) -> PlaceAddress {
        kv.node.elementsLying.address(Swift.Int(row.node))
    }

    /// Where the key or the value of `kv` lies.
    func entryPlace(_ kv: TreeHandle<MapKey, Payload>, _ row: NodeRow, key: Swift.Bool) -> PlaceAddress {
        let index = Swift.UInt(kv.index)
        return nodePlace(kv, row).at(key ? row.keys &+ index &* row.key : row.values &+ index &* row.value)
    }

    /// The place of the key of `kv`, where it lies.
    func rowKeyPlace(_ kv: TreeHandle<MapKey, Payload>, _ row: NodeRow) -> MutRef<MapKey> {
        RawPointers.fixed(kv.key, at: entryPlace(kv, row, key: true))
    }

    /// The place of the value of `kv`, where it lies.
    func rowValuePlace(_ kv: TreeHandle<MapKey, Payload>, _ row: NodeRow) -> MutRef<Payload> {
        place(kv).placed(at: entryPlace(kv, row, key: false))
    }

    /// `get` and `get_mut`, of the place where the value lies.
    public func getPlaced(_ key: MapKey, _ row: NodeRow) throws(Panic) -> MutRef<Payload>? {
        try found(key).map { (kv: TreeHandle<MapKey, Payload>) in rowValuePlace(kv, row) }
    }

    /// `get`, of a key the map's keys borrow as, of the place where the value lies.
    public func getPlacedBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type, _ row: NodeRow
    ) throws(Panic) -> MutRef<Payload>?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try foundBorrowed(key, borrowing, ordered).map { (kv: TreeHandle<MapKey, Payload>) in rowValuePlace(kv, row) }
    }

    /// `Index`, of the place where the value of `key` lies, which there must be.
    public func indexPlaced(_ key: MapKey, _ row: NodeRow, at location: Location) throws(Panic) -> MutRef<Payload> {
        guard let place = try getPlaced(key, row) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return place
    }

    /// `Index` by a key the map's keys borrow as, of the place where the value lies.
    public func indexBorrowedPlaced<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type, _ row: NodeRow, at location: Location
    ) throws(Panic) -> MutRef<Payload>
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        guard let place = try getPlacedBorrowed(key, borrowing, ordered, row) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return place
    }

    /// `keys`, of the place of each key.
    public func keysPlaced(_ row: NodeRow) -> Listed<MutRef<MapKey>> {
        Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in rowKeyPlace(kv, row) })
    }

    /// `values` and `values_mut`, of the place of each value.
    public func valuesPlaced(_ row: NodeRow) -> Listed<MutRef<Payload>> {
        Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in rowValuePlace(kv, row) })
    }

    /// `iter` and `iter_mut`, each key and value as `keyPart` and `valuePart` make it of its place.
    public func iterPlaced<KeyPart, ValuePart>(
        _ row: NodeRow, _ keyPart: (MutRef<MapKey>) -> KeyPart, _ valuePart: (MutRef<Payload>) -> ValuePart
    ) -> Listed<(KeyPart, ValuePart)> {
        Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in
            (keyPart(rowKeyPlace(kv, row)), valuePart(rowValuePlace(kv, row)))
        })
    }

    /// `get_key_value`, of a key the map's keys borrow as, its key and value as `keyPart` and
    /// `valuePart` make it of its place.
    public func getKeyValuePlacedBorrowed<
        Query, Borrowing: BorrowWitness, Ordered: OrdWitness, KeyPart, ValuePart
    >(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type, _ row: NodeRow,
        _ keyPart: (MutRef<MapKey>) -> KeyPart, _ valuePart: (MutRef<Payload>) -> ValuePart
    ) throws(Panic) -> (KeyPart, ValuePart)?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try foundBorrowed(key, borrowing, ordered).map { (kv: TreeHandle<MapKey, Payload>) in
            (keyPart(rowKeyPlace(kv, row)), valuePart(rowValuePlace(kv, row)))
        }
    }

    /// `first_key_value`, its key and value as `keyPart` and `valuePart` make it of its place.
    public func firstKeyValuePlaced<KeyPart, ValuePart>(
        _ row: NodeRow, _ keyPart: (MutRef<MapKey>) -> KeyPart, _ valuePart: (MutRef<Payload>) -> ValuePart
    ) -> (KeyPart, ValuePart)? {
        firstKv().map { (kv: TreeHandle<MapKey, Payload>) in (keyPart(rowKeyPlace(kv, row)), valuePart(rowValuePlace(kv, row))) }
    }

    /// `last_key_value`, its key and value as `keyPart` and `valuePart` make it of its place.
    public func lastKeyValuePlaced<KeyPart, ValuePart>(
        _ row: NodeRow, _ keyPart: (MutRef<MapKey>) -> KeyPart, _ valuePart: (MutRef<Payload>) -> ValuePart
    ) -> (KeyPart, ValuePart)? {
        lastKv().map { (kv: TreeHandle<MapKey, Payload>) in (keyPart(rowKeyPlace(kv, row)), valuePart(rowValuePlace(kv, row))) }
    }
}

extension BTreeSet {
    /// `get`, of the place where the element lies.
    public func getPlaced(_ value: Held, _ row: NodeRow) throws(Panic) -> MutRef<Held>? {
        try map.found(value).map { (kv: TreeHandle<Held, ()>) in map.rowKeyPlace(kv, row) }
    }

    /// `get`, of a value the set's elements borrow as, of the place where the element lies.
    public func getPlacedBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ value: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type, _ row: NodeRow
    ) throws(Panic) -> MutRef<Held>?
    where Borrowing.Value == Held, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try map.foundBorrowed(value, borrowing, ordered).map { (kv: TreeHandle<Held, ()>) in map.rowKeyPlace(kv, row) }
    }

    /// `iter`, of the place of each element.
    public func iterPlaced(_ row: NodeRow) -> Listed<MutRef<Held>> { map.keysPlaced(row) }

    /// `first`, of the place where the element lies.
    public func firstPlaced(_ row: NodeRow) -> MutRef<Held>? {
        map.firstKv().map { (kv: TreeHandle<Held, ()>) in map.rowKeyPlace(kv, row) }
    }

    /// `last`, of the place where the element lies.
    public func lastPlaced(_ row: NodeRow) -> MutRef<Held>? {
        map.lastKv().map { (kv: TreeHandle<Held, ()>) in map.rowKeyPlace(kv, row) }
    }
}

extension Iter {
    /// The values the references it yields refer to, where each keeps where it lies.
    public func placedValues<Value>() -> MapIter<Item, Value> where Item == MutRef<Value> {
        map { (place: MutRef<Value>) in place.value }
    }

    /// `copied` of references that keep where they lie: the values they refer to.
    public func placedCopied<Value>() -> CopiedIter<Value> where Item == MutRef<Value> {
        CopiedIter(placedValues())
    }
}

extension Optional {
    /// `copied` of a reference that keeps where it lies: the value it refers to.
    public func placedValue<Value>() -> Value? where Wrapped == MutRef<Value> {
        self?.value
    }
}

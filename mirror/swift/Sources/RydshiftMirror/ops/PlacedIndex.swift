// The impls of `Index` and `IndexMut` of the standard library's collections in a program that reads
// the addresses of what they lend: each beside how what the collection holds is laid out, by which
// `indexLent` says where the part lies.

/// How what a collection holds lies.
public protocol LaidKind {
    associatedtype Row
    static var row: Row { get }
}

/// A row of elements each laid out as `Element`, a layout generic code is handed.
public enum LaidElement<Element: SortLayoutKind>: LaidKind {
    public static var row: ElementRow { ElementRow(Element.rust) }
}

/// The entries, `(K, V)`, of a hash table, each laid out as `Entry`.
public enum LaidEntry<Entry: SortLayoutKind>: LaidKind {
    public static var row: EntryRow {
        let entry = Entry.rust
        return EntryRow(
            Swift.UInt(entry.size), Swift.UInt(entry.align),
            Swift.UInt(entry.fieldOffset(0, 0)), Swift.UInt(entry.fieldOffset(0, 1)))
    }
}

/// The nodes of a B-tree, each laid out as `Leaf`, its keys and values as `Key` and `Value`: the
/// library's `LeafNode`, whose fields `keys` and `vals` are its fourth and fifth. Generated code
/// names it of no library that has them elsewhere.
public enum LaidNode<Leaf: SortLayoutKind, Key: SortLayoutKind, Value: SortLayoutKind>: LaidKind {
    public static var row: NodeRow {
        let leaf = Leaf.rust
        return NodeRow(
            node: Swift.UInt(leaf.size), key: Swift.UInt(Key.rust.size), value: Swift.UInt(Value.rust.size),
            keys: Swift.UInt(leaf.fieldOffset(0, 3)), values: Swift.UInt(leaf.fieldOffset(0, 4)))
    }
}

/// The row of what `Access` reaches of a place, whose elements lie as `Kind` says.
enum LaidRow<Access: RangeIndexAccess, Kind: LaidKind> where Kind.Row == ElementRow {
    static func of(_ value: MutRef<Access.Value>) -> MutSlice<Access.Element> {
        Access.mutable(value).laidOut(Kind.row)
    }
}

/// `Index` of a vector, an array or a slice, as `Own` is, by what `Indexing` reaches of a slice.
public enum PlacedIndex<
    Own: IndexWitness, Access: RangeIndexAccess, Kind: LaidKind, Indexing: SliceIndexWitness
>: IndexWitness
where Own.Value == Access.Value, Own.Idx == Indexing.Value, Own.Output == Indexing.Output,
    Indexing.Container == ArraySlice<Access.Element>, Indexing.Lending == MutSlice<Access.Element>,
    Kind.Row == ElementRow
{
    public typealias Value = Access.Value
    public typealias Idx = Indexing.Value
    public typealias Output = Indexing.Output

    public static func index(_ value: Value, _ index: Idx, at location: Location) throws(Panic) -> Output {
        try Own.index(value, index, at: location)
    }

    public static func indexLent(_ value: MutRef<Value>, _ index: Idx, at location: Location) throws(Panic)
        -> MutRef<Output>
    {
        let row = LaidRow<Access, Kind>.of(value)
        return try Indexing.indexLent(index, row.shared, row, at: location)
    }
}

/// `IndexMut` of the same, whose `Index` is the one that says where what it lends lies.
public enum PlacedIndexMut<
    Own: IndexMutWitness, Access: RangeIndexAccess, Kind: LaidKind, Indexing: SliceIndexWitness
>: IndexMutWitness
where Own.Value == Access.Value, Own.Idx == Indexing.Value, Own.Lent == Indexing.Lent,
    Own.Bound0.Output == Indexing.Output,
    Indexing.Container == ArraySlice<Access.Element>, Indexing.Lending == MutSlice<Access.Element>,
    Kind.Row == ElementRow
{
    public typealias Value = Access.Value
    public typealias Idx = Indexing.Value
    public typealias Lent = Indexing.Lent
    public typealias Bound0 = PlacedIndex<Own.Bound0, Access, Kind, Indexing>

    public static func indexMut(_ value: MutRef<Value>, _ index: Idx, at location: Location) throws(Panic) -> Lent {
        try Indexing.indexMut(index, LaidRow<Access, Kind>.of(value), at: location)
    }
}

/// `Index<usize>` of a deque.
public enum PlacedDequeIndex<Held, Kind: LaidKind>: IndexWitness where Kind.Row == ElementRow {
    public typealias Value = VecDeque<Held>
    public typealias Idx = Swift.UInt
    public typealias Output = Held

    public static func index(_ value: Value, _ index: Idx, at location: Location) throws(Panic) -> Held {
        try value.index(index, at: location)
    }

    public static func indexLent(_ value: MutRef<Value>, _ index: Idx, at location: Location) throws(Panic)
        -> MutRef<Held>
    {
        try value.value.indexPlaced(index, Kind.row, at: location)
    }
}

/// `IndexMut<usize>` of a deque: what `Own` lends, where a reference to an element is its place.
public enum PlacedDequeIndexMut<Own: IndexMutWitness, Held, Kind: LaidKind>: IndexMutWitness
where Own.Value == VecDeque<Held>, Own.Idx == Swift.UInt, Kind.Row == ElementRow {
    public typealias Value = VecDeque<Held>
    public typealias Idx = Swift.UInt
    public typealias Lent = Own.Lent
    public typealias Bound0 = PlacedDequeIndex<Held, Kind>

    public static func indexMut(_ value: MutRef<Value>, _ index: Idx, at location: Location) throws(Panic) -> Lent {
        let place = try value.value.indexPlaced(index, Kind.row, at: location)
        if let placed = place as? Lent { return placed }
        return try Own.indexMut(value, index, at: location)
    }
}

/// `Index<&Q>` of a hash map whose entries lie as `Kind` says.
public enum PlacedHashMapIndex<
    Key, Payload, State, Query, Borrowing: BorrowWitness, Hashing: HashWitness,
    Comparing: PartialEqWitness, Building: BuildHasherWitness, Kind: LaidKind
>: IndexWitness
where Borrowing.Value == Key, Borrowing.Borrowed == Query, Hashing.Value == Query,
    Comparing.Value == Query, Comparing.Other == Query, Building.Value == State, Kind.Row == EntryRow
{
    public typealias Value = HashMap<Key, Payload, State>
    public typealias Idx = Query
    public typealias Output = Payload

    public static func index(_ value: Value, _ key: Query, at location: Location) throws(Panic) -> Payload {
        try HashMapIndex<Key, Payload, State, Query, Borrowing, Hashing, Comparing, Building>
            .index(value, key, at: location)
    }

    public static func indexLent(_ value: MutRef<Value>, _ key: Query, at location: Location) throws(Panic)
        -> MutRef<Payload>
    {
        return try value.value.indexBorrowedPlaced(
            key, Borrowing.self, Hashing.self, Comparing.self, Building.self, Kind.row, at: location)
    }
}

/// `Index<&Q>` of a tree map whose nodes lie as `Kind` says.
public enum PlacedBTreeMapIndex<
    Key, Payload, Query, Borrowing: BorrowWitness, Ordered: OrdWitness,
    Kind: LaidKind
>: IndexWitness
where Borrowing.Value == Key, Borrowing.Borrowed == Query, Ordered.Value == Query, Kind.Row == NodeRow {
    public typealias Value = BTreeMap<Key, Payload>
    public typealias Idx = Query
    public typealias Output = Payload

    public static func index(_ value: Value, _ key: Query, at location: Location) throws(Panic) -> Payload {
        try BTreeMapIndex<Key, Payload, Query, Borrowing, Ordered>.index(value, key, at: location)
    }

    public static func indexLent(_ value: MutRef<Value>, _ key: Query, at location: Location) throws(Panic)
        -> MutRef<Payload>
    {
        return try value.value.indexBorrowedPlaced(key, Borrowing.self, Ordered.self, Kind.row, at: location)
    }
}

/// `Own`, an `Index<&Q>`, handed its key as the place the key lies in.
public enum IndexByPlace<Own: IndexWitness>: IndexWitness {
    public typealias Value = Own.Value
    public typealias Idx = MutRef<Own.Idx>
    public typealias Output = Own.Output

    public static func index(_ value: Value, _ key: Idx, at location: Location) throws(Panic) -> Output {
        try Own.index(value, key.value, at: location)
    }

    public static func indexLent(_ value: MutRef<Value>, _ key: Idx, at location: Location) throws(Panic)
        -> MutRef<Output>
    {
        try Own.indexLent(value, key.value, at: location)
    }
}

/// `Own`, an `Index<&[T]>`, handed its key as the window of where the key's elements lie.
public enum IndexByRow<Own: IndexWitness, Element>: IndexWitness where Own.Idx == ArraySlice<Element> {
    public typealias Value = Own.Value
    public typealias Idx = MutSlice<Element>
    public typealias Output = Own.Output

    public static func index(_ value: Value, _ key: Idx, at location: Location) throws(Panic) -> Output {
        try Own.index(value, key.shared, at: location)
    }

    public static func indexLent(_ value: MutRef<Value>, _ key: Idx, at location: Location) throws(Panic)
        -> MutRef<Output>
    {
        try Own.indexLent(value, key.shared, at: location)
    }
}

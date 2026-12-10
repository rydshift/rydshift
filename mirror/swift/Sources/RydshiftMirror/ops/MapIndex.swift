/// `Index<&Q>` of `HashMap<K, V, S>`, using the impl's borrowed-key proofs.
public enum HashMapIndex<
    Key, Payload, State, Query, Borrowing: BorrowWitness, Hashing: HashWitness,
    Comparing: PartialEqWitness, Building: BuildHasherWitness
>: IndexWitness
where Borrowing.Value == Key, Borrowing.Borrowed == Query, Hashing.Value == Query,
    Comparing.Value == Query, Comparing.Other == Query, Building.Value == State
{
    public typealias Value = HashMap<Key, Payload, State>
    public typealias Idx = Query
    public typealias Output = Payload

    public static func index(
        _ value: HashMap<Key, Payload, State>, _ key: Query, at location: Location
    ) throws(Panic) -> Payload {
        let hash = try Building.hashOne(value.state, key, Hashing.self)
        let found = try value.table.find(hash) { (entry: (key: Key, value: Payload)) throws(Panic) in
            try Comparing.eq(
                key, try Borrowing.borrow(entry.key),
                at: StdLocations.current.collections.hashMapEquivalentKey)
        }
        guard let found else { try Panics.raise("no entry found for key", at: location) }
        return value.table.item(found).value
    }
}

/// `Index<&Q>` of `BTreeMap<K, V>`, searching the tree with the impl's borrowed-key ordering.
public enum BTreeMapIndex<
    Key, Payload, Query, Borrowing: BorrowWitness, Ordered: OrdWitness
>: IndexWitness
where Borrowing.Value == Key, Borrowing.Borrowed == Query, Ordered.Value == Query {
    public typealias Value = BTreeMap<Key, Payload>
    public typealias Idx = Query
    public typealias Output = Payload

    public static func index(
        _ value: BTreeMap<Key, Payload>, _ key: Query, at location: Location
    ) throws(Panic) -> Payload {
        let found = try value.root?.searchBorrowedTree(key) {
            (sought: Query, stored: Key) throws(Panic) -> Ordering in
            try Ordered.cmp(sought, try Borrowing.borrow(stored))
        }
        guard case .kv(let pair) = found else {
            try Panics.raise("no entry found for key", at: location)
        }
        return pair.value
    }
}

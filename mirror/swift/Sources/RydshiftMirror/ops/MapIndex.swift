/// `Index<&Q>` of `HashMap<K, V, S>`, using the impl's borrowed-key proofs.
public enum HashMapIndex<
    K, V, S, Q, Borrowing: BorrowWitness, Hashing: HashWitness,
    Comparing: PartialEqWitness, Building: BuildHasherWitness
>: IndexWitness
where Borrowing.Value == K, Borrowing.Borrowed == Q, Hashing.Value == Q,
    Comparing.Value == Q, Comparing.Other == Q, Building.Value == S
{
    public typealias Value = HashMap<K, V, S>
    public typealias Idx = Q
    public typealias Output = V

    public static func index(
        _ value: HashMap<K, V, S>, _ key: Q, at location: Location
    ) throws(Panic) -> V {
        let hash = try Building.hashOne(value.state, key, Hashing.self)
        let found = try value.table.find(hash) { (entry: (key: K, value: V)) throws(Panic) in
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
    K, V, Q, Borrowing: BorrowWitness, Ordered: OrdWitness
>: IndexWitness
where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
    public typealias Value = BTreeMap<K, V>
    public typealias Idx = Q
    public typealias Output = V

    public static func index(
        _ value: BTreeMap<K, V>, _ key: Q, at location: Location
    ) throws(Panic) -> V {
        let found = try value.root?.searchBorrowedTree(key) {
            (sought: Q, stored: K) throws(Panic) -> Ordering in
            try Ordered.cmp(sought, try Borrowing.borrow(stored))
        }
        guard case .kv(let pair) = found else {
            try Panics.raise("no entry found for key", at: location)
        }
        return pair.value
    }
}

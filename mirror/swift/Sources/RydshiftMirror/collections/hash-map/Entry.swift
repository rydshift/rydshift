/// `hash_map::Entry`: made by one hash of its key and one search, which every operation on it
/// builds on, as Rust's does. A vacant entry has made room for itself.
public final class HashEntry<K, V> {
    let table: RawTable<(key: K, value: V)>
    let given: K
    let hash: UInt64
    /// The bucket of an occupied entry.
    var index: Swift.Int?

    init(_ table: RawTable<(key: K, value: V)>, _ given: K, _ hash: UInt64, _ index: Swift.Int?) {
        self.table = table
        self.given = given
        self.hash = hash
        self.index = index
    }

    /// The key an occupied entry holds, or the one a vacant entry was given.
    public var key: K {
        index.map { (index: Swift.Int) in table.item(index).key } ?? given
    }

    func inserted(_ value: V) -> MutRef<V> {
        let made = table.insertNoGrow(hash, (given, value))
        index = made
        return valuePlace(table, made)
    }

    /// The entry's value, or `value` inserted.
    public func orInsert(_ value: V) -> MutRef<V> {
        guard let index else { return inserted(value) }
        return valuePlace(table, index)
    }

    public func orInsertWith(_ make: () throws(Panic) -> V) throws(Panic) -> MutRef<V> {
        guard let index else { return inserted(try make()) }
        return valuePlace(table, index)
    }

    public func orInsertWithKey(_ make: (K) throws(Panic) -> V) throws(Panic) -> MutRef<V> {
        guard let index else { return inserted(try make(given)) }
        return valuePlace(table, index)
    }

    public func orDefault<Making: DefaultWitness>(_ making: Making.Type) throws(Panic) -> MutRef<V>
    where Making.Value == V {
        try orInsertWith { () throws(Panic) in try Making.default() }
    }

    /// The entry, its value changed by `modify` where it is occupied.
    public func andModify(_ modify: (MutRef<V>) throws(Panic) -> Void) throws(Panic) -> HashEntry<K, V> {
        if let index { try modify(valuePlace(table, index)) }
        return self
    }

    /// `and_modify` of a value that is an object, which a `&mut` of is the object.
    public func andModifyObject(_ modify: (V) throws(Panic) -> Void) throws(Panic) -> HashEntry<K, V> {
        if let index { try modify(table.item(index).value) }
        return self
    }
}

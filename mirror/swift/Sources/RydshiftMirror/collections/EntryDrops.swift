/// What a keyed collection drops its keys and values with, where either has a destructor: the
/// glue of each, which a collection of neither is made without.
public struct EntryDrops<K, V> {
    public let key: ((K) throws(Panic) -> Void)?
    public let value: ((V) throws(Panic) -> Void)?

    public init(key: ((K) throws(Panic) -> Void)?, value: ((V) throws(Panic) -> Void)?) {
        self.key = key
        self.value = value
    }

    /// Drops nothing.
    public static var none: EntryDrops<K, V> { EntryDrops(key: nil, value: nil) }

    func dropKey(_ key: K) throws(Panic) { try self.key?(key) }
    func dropValue(_ value: V) throws(Panic) { try self.value?(value) }

    /// Drops a pair as Rust drops a tuple: its value goes even when its key's destructor panics.
    func dropPair(_ key: K, _ value: V) throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try dropKey(key) }, { () throws(Panic) in try dropValue(value) })
    }

    /// Drops each pair in turn; after one panics, the rest are dropped as the panic unwinds.
    func dropPairs(_ pairs: [(K, V)]) throws(Panic) {
        try Panics.dropAll(pairs) { (pair: (K, V)) throws(Panic) in try dropPair(pair.0, pair.1) }
    }
}

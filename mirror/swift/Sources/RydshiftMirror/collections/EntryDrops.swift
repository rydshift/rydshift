/// What a keyed collection drops its keys and values with, where either has a destructor: the
/// glue of each, which a collection of neither is made without.
public struct EntryDrops<Key, Payload> {
    public let key: ((Key) throws(Panic) -> Void)?
    public let value: ((Payload) throws(Panic) -> Void)?

    public init(key: ((Key) throws(Panic) -> Void)?, value: ((Payload) throws(Panic) -> Void)?) {
        self.key = key
        self.value = value
    }

    /// Drops nothing.
    public static var none: EntryDrops<Key, Payload> { EntryDrops(key: nil, value: nil) }

    func dropKey(_ key: Key) throws(Panic) { try self.key?(key) }
    func dropValue(_ value: Payload) throws(Panic) { try self.value?(value) }

    /// Drops a pair as Rust drops a tuple: its value goes even when its key's destructor panics.
    func dropPair(_ key: Key, _ value: Payload) throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try dropKey(key) }, { () throws(Panic) in try dropValue(value) })
    }

    /// Drops each pair in turn; after one panics, the rest are dropped as the panic unwinds.
    func dropPairs(_ pairs: [(Key, Payload)]) throws(Panic) {
        try Panics.dropAll(pairs) { (pair: (Key, Payload)) throws(Panic) in try dropPair(pair.0, pair.1) }
    }
}

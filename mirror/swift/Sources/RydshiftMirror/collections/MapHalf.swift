/// A map's `IntoKeys` or `IntoValues`: its entries by value, each giving one half and dropping
/// the other as it is taken, as Rust's maps the map's `IntoIter`. What it still holds drops with
/// the entries' iterator.
public final class MapHalf<K, V, Item>: Iter<Item> {
    let entries: Iter<(K, V)>
    let half: ((K, V)) -> Item
    let dropOther: (((K, V)) throws(Panic) -> Void)?

    init(
        _ entries: Iter<(K, V)>, _ half: @escaping ((K, V)) -> Item,
        _ dropOther: (((K, V)) throws(Panic) -> Void)?
    ) {
        self.entries = entries
        self.half = half
        self.dropOther = dropOther
    }

    /// The half of `pair` it gives, once the other half is dropped. A panic there loses the half
    /// it was giving, which Rust's closure had moved into what it returns and no unwind drops.
    func taken(_ pair: (K, V)) throws(Panic) -> Item {
        try dropOther?(pair)
        return half(pair)
    }

    override public func next() throws(Panic) -> Item? {
        guard let pair = try entries.next() else { return nil }
        return try taken(pair)
    }

    override public func nextBack() throws(Panic) -> Item? {
        guard let pair = try entries.nextBack() else { return nil }
        return try taken(pair)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        try entries.sizeHint()
    }

    override public func drop() throws(Panic) {
        try entries.drop()
    }
}

/// How generated code makes a `MapHalf` of a map's entries.
public enum MapHalves {
    /// `into_keys`: each key, its value dropped by `dropValue` as it is taken.
    public static func keys<K, V>(
        _ entries: Iter<(K, V)>, droppingValue dropValue: ((V) throws(Panic) -> Void)?
    ) -> MapHalf<K, V, K> {
        MapHalf<K, V, K>(
            entries, { (pair: (K, V)) in pair.0 },
            dropping(dropValue) { (pair: (K, V)) in pair.1 })
    }

    /// `into_values`: each value, its key dropped by `dropKey` as it is taken.
    public static func values<K, V>(
        _ entries: Iter<(K, V)>, droppingKey dropKey: ((K) throws(Panic) -> Void)?
    ) -> MapHalf<K, V, V> {
        MapHalf<K, V, V>(
            entries, { (pair: (K, V)) in pair.1 },
            dropping(dropKey) { (pair: (K, V)) in pair.0 })
    }

    /// The drop of the half of an entry `part` gives, by `drop`, where it has one.
    static func dropping<K, V, Part>(
        _ drop: ((Part) throws(Panic) -> Void)?, _ part: @escaping ((K, V)) -> Part
    ) -> (((K, V)) throws(Panic) -> Void)? {
        guard let drop else { return nil }
        return { (pair: (K, V)) throws(Panic) in try drop(part(pair)) }
    }
}

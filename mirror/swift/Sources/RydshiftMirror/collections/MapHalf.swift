/// A map's `IntoKeys` or `IntoValues`: its entries by value, each giving one half and dropping
/// the other as it is taken, as Rust's maps the map's `IntoIter`. What it still holds drops with
/// the entries' iterator.
public final class MapHalf<Key, Payload, Item>: Iter<Item> {
    let entries: Iter<(Key, Payload)>
    let half: ((Key, Payload)) -> Item
    let dropOther: (((Key, Payload)) throws(Panic) -> Void)?

    init(
        _ entries: Iter<(Key, Payload)>, _ half: @escaping ((Key, Payload)) -> Item,
        _ dropOther: (((Key, Payload)) throws(Panic) -> Void)?
    ) {
        self.entries = entries
        self.half = half
        self.dropOther = dropOther
    }

    /// The half of `pair` it gives, once the other half is dropped. A panic there loses the half
    /// it was giving, which Rust's closure had moved into what it returns and no unwind drops.
    func taken(_ pair: (Key, Payload)) throws(Panic) -> Item {
        try dropOther?(pair)
        return half(pair)
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let pair = try entries.next() else { return nil }
        return try taken(pair)
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        guard let pair = try entries.nextBack() else { return nil }
        return try taken(pair)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        try entries.sizeHint()
    }

    override func dropImpl() throws(Panic) {
        try entries.drop()
    }
}

/// How generated code makes a `MapHalf` of a map's entries.
public enum MapHalves {
    /// `into_keys`: each key, its value dropped by `dropValue` as it is taken.
    public static func keys<Key, Payload>(
        _ entries: Iter<(Key, Payload)>, droppingValue dropValue: ((Payload) throws(Panic) -> Void)?
    ) -> MapHalf<Key, Payload, Key> {
        MapHalf<Key, Payload, Key>(
            entries, { (pair: (Key, Payload)) in pair.0 },
            dropping(dropValue) { (pair: (Key, Payload)) in pair.1 })
    }

    /// `into_values`: each value, its key dropped by `dropKey` as it is taken.
    public static func values<Key, Payload>(
        _ entries: Iter<(Key, Payload)>, droppingKey dropKey: ((Key) throws(Panic) -> Void)?
    ) -> MapHalf<Key, Payload, Payload> {
        MapHalf<Key, Payload, Payload>(
            entries, { (pair: (Key, Payload)) in pair.1 },
            dropping(dropKey) { (pair: (Key, Payload)) in pair.0 })
    }

    /// The drop of the half of an entry `part` gives, by `drop`, where it has one.
    static func dropping<Key, Payload, Part>(
        _ drop: ((Part) throws(Panic) -> Void)?, _ part: @escaping ((Key, Payload)) -> Part
    ) -> (((Key, Payload)) throws(Panic) -> Void)? {
        guard let drop else { return nil }
        return { (pair: (Key, Payload)) throws(Panic) in try drop(part(pair)) }
    }
}

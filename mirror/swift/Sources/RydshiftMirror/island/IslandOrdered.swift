// The codecs of an ordered map and set: the length, then each key and its value, or each element,
// in order. The island writes them in order, so the collection is built again by pushing them onto
// the tree's right border as Rust's `bulk_push` does, and no key is compared.

extension IslandCodecs {
    /// `BTreeMap<K, V>`, whose keys `Ordered` compares once the program holds it.
    public static func btreeMap<Key, Payload, Ordered: OrdWitness>(
        _ key: IslandCodec<Key>, _ value: IslandCodec<Payload>, _ ordered: Ordered.Type,
        _ drops: EntryDrops<Key, Payload> = .none
    ) -> IslandCodec<BTreeMap<Key, Payload>> where Ordered.Value == Key {
        IslandCodec(
            encode: { (map: BTreeMap<Key, Payload>, writer: inout IslandWriter) throws(Panic) in
                let pairs = map.pairs
                try writer.length(pairs.count)
                for (held, paired) in pairs {
                    try key.encode(held, &writer)
                    try value.encode(paired, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> BTreeMap<Key, Payload> in
                let length = try reader.length()
                var pairs: [(Key, Payload)] = []
                for _ in 0..<length {
                    let held = try key.decode(&reader)
                    pairs.append((held, try value.decode(&reader)))
                }
                let map = BTreeMap<Key, Payload>.new(ordered, drops)
                if pairs.isEmpty { return map }
                let (root, count) = TreeNode<Key, Payload>(height: 0).bulkPush(pairs)
                map.root = root
                map.length = count
                return map
            })
    }

    /// `BTreeSet<T>`, whose elements `Ordered` compares once the program holds it.
    public static func btreeSet<Element, Ordered: OrdWitness>(
        _ element: IslandCodec<Element>, _ ordered: Ordered.Type
    ) -> IslandCodec<BTreeSet<Element>> where Ordered.Value == Element {
        IslandCodec(
            encode: { (set: BTreeSet<Element>, writer: inout IslandWriter) throws(Panic) in
                let pairs = set.map.pairs
                try writer.length(pairs.count)
                for (held, _) in pairs { try element.encode(held, &writer) }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> BTreeSet<Element> in
                let elements = try IslandCodecs.repeated(element, try reader.length(), &reader)
                let set = BTreeSet<Element>.new(ordered)
                if elements.isEmpty { return set }
                let (root, count) = TreeNode<Element, ()>(height: 0).bulkPush(elements.map { (held: Element) in (held, ()) })
                set.map.root = root
                set.map.length = count
                return set
            })
    }
}

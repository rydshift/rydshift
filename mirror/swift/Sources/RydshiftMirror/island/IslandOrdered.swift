// The codecs of an ordered map and set: the length, then each key and its value, or each element,
// in order. The island writes them in order, so the collection is built again by pushing them onto
// the tree's right border as Rust's `bulk_push` does, and no key is compared.

extension IslandCodecs {
    /// `BTreeMap<K, V>`, whose keys `Ordered` compares once the program holds it.
    public static func btreeMap<K, V, Ordered: OrdWitness>(
        _ key: IslandCodec<K>, _ value: IslandCodec<V>, _ ordered: Ordered.Type
    ) -> IslandCodec<BTreeMap<K, V>> where Ordered.Value == K {
        IslandCodec(
            encode: { (map: BTreeMap<K, V>, writer: inout IslandWriter) throws(Panic) in
                let pairs = map.pairs
                try writer.length(pairs.count)
                for (held, paired) in pairs {
                    try key.encode(held, &writer)
                    try value.encode(paired, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> BTreeMap<K, V> in
                let length = try reader.length()
                var pairs: [(K, V)] = []
                for _ in 0..<length {
                    let held = try key.decode(&reader)
                    pairs.append((held, try value.decode(&reader)))
                }
                let map = BTreeMap<K, V>.new(ordered)
                if pairs.isEmpty { return map }
                let (root, count) = TreeNode<K, V>(height: 0).bulkPush(pairs)
                map.root = root
                map.length = count
                return map
            })
    }

    /// `BTreeSet<T>`, whose elements `Ordered` compares once the program holds it.
    public static func btreeSet<T, Ordered: OrdWitness>(
        _ element: IslandCodec<T>, _ ordered: Ordered.Type
    ) -> IslandCodec<BTreeSet<T>> where Ordered.Value == T {
        IslandCodec(
            encode: { (set: BTreeSet<T>, writer: inout IslandWriter) throws(Panic) in
                let pairs = set.map.pairs
                try writer.length(pairs.count)
                for (held, _) in pairs { try element.encode(held, &writer) }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> BTreeSet<T> in
                let elements = try IslandCodecs.repeated(element, try reader.length(), &reader)
                let set = BTreeSet<T>.new(ordered)
                if elements.isEmpty { return set }
                let (root, count) = TreeNode<T, ()>(height: 0).bulkPush(elements.map { (held: T) in (held, ()) })
                set.map.root = root
                set.map.length = count
                return set
            })
    }
}

// The codecs of an ordered map and set: the length, the height of its tree, how many pairs each
// of its nodes holds, a node before its children, then each key and its value, or each element,
// in order. The tree is built again node by node, so it has the shape of the one it is a copy of
// and compares a key sought with the keys that one does, and no key is compared to build it.

/// How the keys of an ordered collection that crosses compare once the program holds it.
public struct IslandOrdering<Key> {
    let compare: TreeCompare<Key>

    init(_ compare: @escaping TreeCompare<Key>) {
        self.compare = compare
    }

    public init<Ordered: OrdWitness>(_ ordered: Ordered.Type) where Ordered.Value == Key {
        self.init { (sought: Key, stored: Key) throws(Panic) in try Ordered.cmp(sought, stored) }
    }

    /// Of keys that have no order: the collection was never given one.
    public static var unasked: IslandOrdering<Key> {
        IslandOrdering { (_: Key, _: Key) throws(Panic) in
            fatalError("rydshift: an ordered collection of keys with no order compares two")
        }
    }
}

extension TreeNode {
    /// Writes how many pairs each node of the tree under this one holds.
    func writeCounts(_ writer: inout IslandWriter) {
        writer.number(UInt8(len))
        for edge in edges ?? [] { edge.writeCounts(&writer) }
    }
}

/// How many pairs a node of a tree that is read holds, and the nodes under it.
private struct TreeShape {
    let height: Swift.Int
    let count: Swift.Int
    let children: [TreeShape]

    init(height: Swift.Int, _ reader: inout IslandReader) throws(Panic) {
        let count = Swift.Int(try reader.number(UInt8.self))
        guard count <= treeCapacity else {
            fatalError("rydshift: a tree of the island's answer has a node of \(count) pairs, more than it has room for")
        }
        var children: [TreeShape] = []
        if height > 0 {
            for _ in 0...count { children.append(try TreeShape(height: height - 1, &reader)) }
        }
        self.height = height
        self.count = count
        self.children = children
    }

    /// The tree of the shape whose pairs are what `next` gives in turn, in order.
    func tree<Key, Payload>(_ next: () throws(Panic) -> (Key, Payload)) throws(Panic) -> TreeNode<Key, Payload> {
        let node = TreeNode<Key, Payload>(height: height)
        if let first = children.first { node.edges = [try first.tree(next)] }
        for index in 0..<count {
            let (key, value) = try next()
            node.keys.append(key)
            node.values.append(value)
            if height > 0 { node.edges?.append(try children[index + 1].tree(next)) }
        }
        if height > 0 { node.correctLinks(0, count + 1) }
        return node
    }

    var pairs: Swift.Int {
        children.reduce(count) { (counted: Swift.Int, child: TreeShape) in counted + child.pairs }
    }
}

extension IslandCodecs {
    /// `BTreeMap<K, V>`, whose keys `keys` compares once the program holds it.
    public static func btreeMap<Key, Payload>(
        _ key: IslandCodec<Key>, _ value: IslandCodec<Payload>, keys: IslandOrdering<Key> = .unasked,
        drops: EntryDrops<Key, Payload> = .none
    ) -> IslandCodec<BTreeMap<Key, Payload>> {
        IslandCodec(
            encode: { (map: BTreeMap<Key, Payload>, writer: inout IslandWriter) throws(Panic) in
                try writer.length(map.length)
                writer.number(UInt8(map.root?.height ?? 0))
                if let root = map.root { root.writeCounts(&writer) } else { writer.number(UInt8(0)) }
                for (held, paired) in map.pairs {
                    try key.encode(held, &writer)
                    try value.encode(paired, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> BTreeMap<Key, Payload> in
                let length = try reader.length()
                let shape = try TreeShape(height: Swift.Int(try reader.number(UInt8.self)), &reader)
                guard shape.pairs == length else {
                    fatalError("rydshift: a tree of the island's answer holds \(shape.pairs) pairs, and says \(length)")
                }
                let map = BTreeMap<Key, Payload>(keys.compare, drops)
                if length == 0 { return map }
                map.root = try shape.tree { () throws(Panic) in
                    let held = try key.decode(&reader)
                    return (held, try value.decode(&reader))
                }
                map.length = length
                return map
            },
            // Each key and its value, of which only the value is ever lent to change.
            parts: IslandParts.listed(BTreeMap<Key, Payload>.self, value, { (map: BTreeMap<Key, Payload>, index: Swift.Int) in
                let values = map.valuesMut().items
                return index % 2 == 1 && index / 2 < values.count ? values[index / 2] : nil
            }, keys: (key, { (map: BTreeMap<Key, Payload>, index: Swift.Int) -> Key? in
                let handles = map.handles
                return index % 2 == 0 && index / 2 < handles.count ? handles[index / 2].key : nil
            }), lying: { (map: BTreeMap<Key, Payload>, index: Swift.Int, row: IslandLentRow) -> PlaceAddress? in
                let handles = map.handles
                guard case .nodes(let node) = row, index / 2 < handles.count else { return nil }
                return map.entryPlace(handles[index / 2], node, key: index % 2 == 0)
            }))
    }

    /// `BTreeSet<T>`: the map of its elements.
    public static func btreeSet<Element>(
        _ element: IslandCodec<Element>, keys: IslandOrdering<Element> = .unasked,
        drops: EntryDrops<Element, ()> = .none
    ) -> IslandCodec<BTreeSet<Element>> {
        let map = btreeMap(element, IslandCodecs.unit, keys: keys, drops: drops)
        return IslandCodec(
            encode: { (set: BTreeSet<Element>, writer: inout IslandWriter) throws(Panic) in
                try map.encode(set.map, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> BTreeSet<Element> in
                BTreeSet(try map.decode(&reader))
            },
            parts: IslandParts.listed(BTreeSet<Element>.self, element, { (set: BTreeSet<Element>, index: Swift.Int) in
                let handles = set.map.handles
                return index < handles.count ? RawPointers.fixed(handles[index].key) : nil
            }, lying: { (set: BTreeSet<Element>, index: Swift.Int, row: IslandLentRow) -> PlaceAddress? in
                let handles = set.map.handles
                guard case .nodes(let node) = row, index < handles.count else { return nil }
                return set.map.entryPlace(handles[index], node, key: true)
            }))
    }
}

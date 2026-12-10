// A map whose keys hold what generic code holds otherwise, lent mutably to it, or an entry of one
// handed or given back: a copy of it, each key and each value crossed, which hashes, compares and
// drops what it holds crossed back, so the keys' own impls run on keys of the original's form as
// often and in the order the original's would, and which the original takes back, each crossed
// back, in the layout the code left it, as the call ends.

extension HashMap {
    /// The copy lent mutably to the side that holds its keys as `keyEach` makes them and its values
    /// as `valueEach` does, which keeps the table it was made of.
    public func lentKeyed<LentKey, Lent>(
        _ keyEach: @escaping (MapKey) -> LentKey, _ keyBack: @escaping (LentKey) -> MapKey,
        _ valueEach: @escaping (Payload) -> Lent, _ valueBack: @escaping (Lent) -> Payload
    ) -> HashMap<LentKey, Lent, Hasher> {
        let hashOf = hashOf
        let keyEq = keyEq
        return HashMap<LentKey, Lent, Hasher>(
            state,
            { (key: LentKey) throws(Panic) -> UInt64 in try hashOf(keyBack(key)) },
            { (key: LentKey, other: LentKey, location: Location) throws(Panic) -> Swift.Bool in
                try keyEq(keyBack(key), keyBack(other), location)
            },
            table.lent { (entry: (key: MapKey, value: Payload)) -> (key: LentKey, value: Lent) in
                (key: keyEach(entry.key), value: valueEach(entry.value))
            })
    }

    /// Takes back what `lent`, its copy, holds once the borrow ends, each key and value crossed
    /// back, in the buckets it left them in.
    public func takeBackKeyed<LentKey, Lent>(
        _ lent: HashMap<LentKey, Lent, Hasher>, _ keyBack: (LentKey) -> MapKey, _ valueBack: (Lent) -> Payload
    ) {
        table.takeBack(lent.table) { (entry: (key: LentKey, value: Lent)) -> (key: MapKey, value: Payload) in
            (key: keyBack(entry.key), value: valueBack(entry.value))
        }
        wrote()
    }
}

extension HashEntry {
    /// The entry of the same bucket of a copy of its table, each key and value crossed.
    public func lentKeyed<LentKey, Lent>(
        _ keyEach: @escaping (Key) -> LentKey, _ keyBack: @escaping (LentKey) -> Key,
        _ valueEach: @escaping (Payload) -> Lent, _ valueBack: @escaping (Lent) -> Payload
    ) -> HashEntry<LentKey, Lent> {
        HashEntry<LentKey, Lent>(
            table.lent { (entry: (key: Key, value: Payload)) -> (key: LentKey, value: Lent) in
                (key: keyEach(entry.key), value: valueEach(entry.value))
            },
            keyEach(given), hash, index)
    }

    public func takeBackKeyed<LentKey, Lent>(
        _ lent: HashEntry<LentKey, Lent>, _ keyBack: (LentKey) -> Key, _ valueBack: (Lent) -> Payload
    ) {
        table.takeBack(lent.table) { (entry: (key: LentKey, value: Lent)) -> (key: Key, value: Payload) in
            (key: keyBack(entry.key), value: valueBack(entry.value))
        }
        changed?()
    }

    /// The entry of the same bucket of the table this one's copy was made of, its key crossed back
    /// by `keyBack`, which generic code gives back.
    public func givenBackKeyed<TakenKey, Taken>(
        _ keyBack: (Key) -> TakenKey, _ taken: Taken.Type
    ) -> HashEntry<TakenKey, Taken> {
        guard let origin = table.origin as? RawTable<(key: TakenKey, value: Taken)> else {
            fatalError("rydshift: an entry given back of a table that was lent of none")
        }
        return HashEntry<TakenKey, Taken>(origin, keyBack(given), hash, index)
    }
}

extension BTreeMap {
    /// A copy of the tree, each key and value crossed, comparing and dropping what it holds
    /// crossed back, which keeps the map it was made of.
    public func lentKeyed<LentKey, Lent>(
        _ keyEach: @escaping (MapKey) -> LentKey, _ keyBack: @escaping (LentKey) -> MapKey,
        _ valueEach: @escaping (Payload) -> Lent, _ valueBack: @escaping (Lent) -> Payload
    ) -> BTreeMap<LentKey, Lent> {
        let compare = compare
        let copy = BTreeMap<LentKey, Lent>(
            { (key: LentKey, other: LentKey) throws(Panic) in try compare(keyBack(key), keyBack(other)) },
            EntryDrops(key: crossedDrop(drops.key, keyBack), value: crossedDrop(drops.value, valueBack)))
        copy.root = root.map { (tree: TreeNode<MapKey, Payload>) in tree.crossedPairs(keyEach, valueEach, parent: nil) }
        copy.length = length
        copy.origin = self
        return copy
    }

    /// Takes the tree `lent`, its copy, holds, each key and value crossed back, in the shape the
    /// code left it, and points each entry the code gave back of the copy at this tree.
    public func takeBackKeyed<LentKey, Lent>(
        _ lent: BTreeMap<LentKey, Lent>, _ keyBack: (LentKey) -> MapKey, _ valueBack: (Lent) -> Payload
    ) {
        defer { wrote() }
        root = lent.root.map { (tree: TreeNode<LentKey, Lent>) in
            tree.crossedPairs(keyBack, valueBack, parent: nil)
        }
        length = lent.length
        let repointed = lent.repointed
        lent.repointed = []
        for repoint in repointed { repoint() }
    }
}

extension TreeNode {
    /// This node and those under it, each key and value crossed, under `parent`.
    func crossedPairs<OtherKey, Other>(
        _ keyEach: (Key) -> OtherKey, _ valueEach: (Payload) -> Other, parent: TreeNode<OtherKey, Other>?
    ) -> TreeNode<OtherKey, Other> {
        let made = TreeNode<OtherKey, Other>(height: height)
        made.keys = keys.map(keyEach)
        made.values = values.map(valueEach)
        made.parent = parent
        made.parentIndex = parentIndex
        if let edges {
            var children: [TreeNode<OtherKey, Other>] = []
            for child in edges {
                children.append(child.crossedPairs(keyEach, valueEach, parent: made))
            }
            made.edges = children
        }
        return made
    }
}

extension BTreeEntry {
    /// The entry of the same pair or edge of a copy of its tree, each key and value crossed.
    public func lentKeyed<LentKey, Lent>(
        _ keyEach: @escaping (Key) -> LentKey, _ keyBack: @escaping (LentKey) -> Key,
        _ valueEach: @escaping (Payload) -> Lent, _ valueBack: @escaping (Lent) -> Payload
    ) -> BTreeEntry<LentKey, Lent> {
        let copy = map.lentKeyed(keyEach, keyBack, valueEach, valueBack)
        let pair = kv.map(TreePath.init)
        let gap = edge.map(TreePath.init)
        return BTreeEntry<LentKey, Lent>(
            copy, keyEach(given),
            pair.flatMap { (path: TreePath) in path.handle(in: copy.root) },
            gap.flatMap { (path: TreePath) in path.handle(in: copy.root) })
    }

    public func takeBackKeyed<LentKey, Lent>(
        _ lent: BTreeEntry<LentKey, Lent>, _ keyBack: (LentKey) -> Key, _ valueBack: (Lent) -> Payload
    ) {
        map.takeBackKeyed(lent.map, keyBack, valueBack)
    }

    /// The entry of the same pair or edge of the map this one's copy was made of, its key crossed
    /// back by `keyBack`: pointed at it once the map takes the copy back, as the call ends.
    public func givenBackKeyed<TakenKey, Taken>(
        _ keyBack: (Key) -> TakenKey, _ taken: Taken.Type
    ) -> BTreeEntry<TakenKey, Taken> {
        guard let origin = map.origin as? BTreeMap<TakenKey, Taken> else {
            fatalError("rydshift: an entry given back of a tree that was lent of none")
        }
        let entry = BTreeEntry<TakenKey, Taken>(origin, keyBack(given), nil, nil)
        let pair = kv.map(TreePath.init)
        let gap = edge.map(TreePath.init)
        map.repointed.append {
            entry.kv = pair.flatMap { (path: TreePath) in path.handle(in: origin.root) }
            entry.edge = gap.flatMap { (path: TreePath) in path.handle(in: origin.root) }
        }
        return entry
    }
}

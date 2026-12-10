// A tree map in a place both sides of a call reach, where the other side holds its keys or its
// values otherwise: a view of the original whose every change is made the original's too, in a
// tree of the same shape, as it ends (`Placing.swift`). Each member that changes the map, and each
// place and entry it lends, tests whether the map is a view as the change ends.

extension BTreeMap {
    /// The map as the other side of a call holds it, where both reach it as one place: a view each
    /// of whose changes, each key made back by `keyBack` and each value by `back`, is made this
    /// map's too, in a tree of the same shape, and which then holds this one's values made `toward`
    /// again, in its own nodes, as `Vec.placed` holds its elements: an object of the runtime's the
    /// view's caller puts in it and changes after is a view of this one's too, and a place or an
    /// entry the view lent before reaches the same pair. The view compares each key made back, so
    /// the keys' `cmp` runs as this map's would, and drops what it drops as this map would.
    public func placed<OtherKey, Other>(
        _ keyToward: @escaping (MapKey) -> OtherKey, _ keyBack: @escaping (OtherKey) -> MapKey,
        _ toward: @escaping (Payload) -> Other, _ back: @escaping (Other) -> Payload
    ) -> BTreeMap<OtherKey, Other> {
        if let source = placing?.source as? BTreeMap<OtherKey, Other> { return source }
        let writing = Placing(source: self) { [self] (changed: BTreeMap<OtherKey, Other>) in
            root = changed.root.map { (tree: TreeNode<OtherKey, Other>) in
                tree.crossedPairs(keyBack, back, parent: nil)
            }
            length = changed.length
            wrote()
        }
        let compare = compare
        let made = BTreeMap<OtherKey, Other>(
            { (key: OtherKey, other: OtherKey) throws(Panic) in try compare(keyBack(key), keyBack(other)) },
            EntryDrops(key: crossedDrop(drops.key, keyBack), value: crossedDrop(drops.value, back)),
            placing: writing)
        made.root = root.map { (tree: TreeNode<MapKey, Payload>) in tree.crossedPairs(keyToward, toward, parent: nil) }
        made.length = length
        viewing.add { [weak self, weak made] () -> Swift.Bool in
            guard let self, let made else { return false }
            // A view whose tree has the source's shape keeps its nodes, which what it lent reaches.
            if let view = made.root, let tree = root, view.sameShape(tree) {
                view.refresh(tree, toward)
            } else {
                made.root = root.map { (tree: TreeNode<MapKey, Payload>) in tree.crossedPairs(keyToward, toward, parent: nil) }
            }
            made.length = length
            made.viewers?.refresh()
            return true
        }
        return made
    }

    /// What ends each change: a view makes it its source's, and a source makes each of its live
    /// views hold what it holds again (`Placing.swift`).
    func wrote() {
        placing?.written(self)
        viewers?.refresh()
    }

    /// The live views of this source, made as the first view is.
    var viewing: Viewers {
        if let viewers { return viewers }
        let made = Viewers()
        viewers = made
        return made
    }

    /// `placed` of a map whose keys both sides hold alike.
    public func placed<Other>(_ toward: @escaping (Payload) -> Other, _ back: @escaping (Other) -> Payload) -> BTreeMap<MapKey, Other> {
        placed({ (key: MapKey) in key }, { (key: MapKey) in key }, toward, back)
    }
}

extension TreeNode {
    /// Whether `other` and the nodes under it are of this one's shape, node for node.
    func sameShape<OtherKey, OtherValue>(_ other: TreeNode<OtherKey, OtherValue>) -> Swift.Bool {
        guard keys.count == other.keys.count else { return false }
        switch (edges, other.edges) {
        case (nil, nil): return true
        case (let mine?, let theirs?):
            return mine.count == theirs.count
                && zip(mine, theirs).allSatisfy { (pair: (TreeNode<Key, Payload>, TreeNode<OtherKey, OtherValue>)) in
                    pair.0.sameShape(pair.1)
                }
        default: return false
        }
    }

    /// Holds the values of `source`, a tree of this one's shape, each made by `toward`, in this
    /// node and each under it, which stay the nodes they are.
    func refresh<SourceKey, SourceValue>(
        _ source: TreeNode<SourceKey, SourceValue>, _ toward: (SourceValue) -> Payload
    ) {
        values = source.values.map(toward)
        guard let edges, let sources = source.edges else { return }
        for (child, sourceChild) in zip(edges, sources) { child.refresh(sourceChild, toward) }
    }
}

extension BTreeSet {
    /// The set as the other side of a call holds it, where both reach it as one place: a set of a
    /// view of this one's map (`BTreeMap.placed`), each of whose changes is made this set's too.
    public func placed<Other>(_ toward: @escaping (Held) -> Other, _ back: @escaping (Other) -> Held) -> BTreeSet<Other> {
        BTreeSet<Other>(map.placed(toward, back, { () in () }, { () in () }))
    }
}

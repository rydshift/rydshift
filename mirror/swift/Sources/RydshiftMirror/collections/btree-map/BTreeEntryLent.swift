// An entry of a tree handed to generic code that holds its values otherwise: an entry of a copy of
// its tree, each value crossed, at the same pair or edge of the copy, which the tree takes back,
// each value crossed back, once the call ends and with it the borrow.

extension BTreeEntry {
    /// The entry of the same pair or edge of a copy of its tree, lent to the side that holds its
    /// values as `each` makes them, which drops what it drops crossed back by `back`.
    public func lent<Lent>(_ each: @escaping (Payload) -> Lent, _ back: @escaping (Lent) -> Payload) -> BTreeEntry<Key, Lent> {
        let copy = BTreeMap<Key, Lent>(
            map.compare, EntryDrops(key: map.drops.key, value: crossedDrop(map.drops.value, back)))
        var copied: [ObjectIdentifier: TreeNode<Key, Lent>] = [:]
        copy.root = map.root.map { (tree: TreeNode<Key, Payload>) in tree.lent(each, parent: nil, into: &copied) }
        copy.length = map.length
        copy.origin = map
        let handle = { (held: TreeHandle<Key, Payload>?) -> TreeHandle<Key, Lent>? in
            guard let held, let node = copied[ObjectIdentifier(held.node)] else { return nil }
            return TreeHandle(node: node, index: held.index)
        }
        return BTreeEntry<Key, Lent>(copy, given, handle(kv), handle(edge))
    }

    /// Takes back the tree the copy `lent` reaches once the borrow ends, each value made by
    /// `back`, in the shape the code left it.
    public func takeBack<Lent>(_ lent: BTreeEntry<Key, Lent>, _ back: (Lent) -> Payload) {
        map.takeBack(lent.map, back)
    }

    /// The entry of the same pair or edge of the map this one's copy was made of, which generic
    /// code gives back: pointed at it once the map takes the copy back, as the call ends.
    public func givenBack<Taken>(_ taken: Taken.Type) -> BTreeEntry<Key, Taken> {
        guard let origin = map.origin as? BTreeMap<Key, Taken> else {
            fatalError("rydshift: an entry given back of a tree that was lent of none")
        }
        let entry = BTreeEntry<Key, Taken>(origin, given, nil, nil)
        let pair = kv.map(TreePath.init)
        let gap = edge.map(TreePath.init)
        map.repointed.append {
            entry.kv = pair.flatMap { (path: TreePath) in path.handle(in: origin.root) }
            entry.edge = gap.flatMap { (path: TreePath) in path.handle(in: origin.root) }
        }
        return entry
    }
}

extension TreeNode {
    /// This node and those under it, each value made by `each`, under `parent`, each node of the
    /// copy recorded in `copied` by the node it copies.
    func lent<Lent>(
        _ each: (Payload) -> Lent, parent: TreeNode<Key, Lent>?, into copied: inout [ObjectIdentifier: TreeNode<Key, Lent>]
    ) -> TreeNode<Key, Lent> {
        let made = TreeNode<Key, Lent>(height: height)
        made.keys = keys
        made.values = values.map(each)
        made.parent = parent
        made.parentIndex = parentIndex
        copied[ObjectIdentifier(self)] = made
        if let edges {
            var children: [TreeNode<Key, Lent>] = []
            for child in edges {
                children.append(child.lent(each, parent: made, into: &copied))
            }
            made.edges = children
        }
        return made
    }
}

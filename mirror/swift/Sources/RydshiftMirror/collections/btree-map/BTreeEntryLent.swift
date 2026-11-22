// An entry of a tree handed to generic code that holds its values otherwise: an entry of a copy of
// its tree, each value crossed, at the same pair or edge of the copy, which the tree takes back,
// each value crossed back, once the call ends and with it the borrow.

extension BTreeEntry {
    /// The entry of the same pair or edge of a copy of its tree, lent to the side that holds its
    /// values as `each` makes them, which drops what it drops crossed back by `back`.
    public func lent<Lent>(_ each: @escaping (V) -> Lent, _ back: @escaping (Lent) -> V) -> BTreeEntry<K, Lent> {
        let copy = BTreeMap<K, Lent>(
            map.compare, EntryDrops(key: map.drops.key, value: crossedDrop(map.drops.value, back)))
        var copied: [ObjectIdentifier: TreeNode<K, Lent>] = [:]
        copy.root = map.root.map { (tree: TreeNode<K, V>) in tree.lent(each, parent: nil, into: &copied) }
        copy.length = map.length
        let handle = { (held: TreeHandle<K, V>?) -> TreeHandle<K, Lent>? in
            guard let held, let node = copied[ObjectIdentifier(held.node)] else { return nil }
            return TreeHandle(node: node, index: held.index)
        }
        return BTreeEntry<K, Lent>(copy, given, handle(kv), handle(edge))
    }

    /// Takes back the tree the copy `lent` reaches once the borrow ends, each value made by
    /// `back`, in the shape the code left it.
    public func takeBack<Lent>(_ lent: BTreeEntry<K, Lent>, _ back: (Lent) -> V) {
        map.root = lent.map.root.map { (tree: TreeNode<K, Lent>) in tree.crossed(back, parent: nil) }
        map.length = lent.map.length
    }
}

extension TreeNode {
    /// This node and those under it, each value made by `each`, under `parent`, each node of the
    /// copy recorded in `copied` by the node it copies.
    func lent<Lent>(
        _ each: (V) -> Lent, parent: TreeNode<K, Lent>?, into copied: inout [ObjectIdentifier: TreeNode<K, Lent>]
    ) -> TreeNode<K, Lent> {
        let made = TreeNode<K, Lent>(height: height)
        made.keys = keys
        made.values = values.map(each)
        made.parent = parent
        made.parentIndex = parentIndex
        copied[ObjectIdentifier(self)] = made
        if let edges {
            var children: [TreeNode<K, Lent>] = []
            for child in edges {
                children.append(child.lent(each, parent: made, into: &copied))
            }
            made.edges = children
        }
        return made
    }
}

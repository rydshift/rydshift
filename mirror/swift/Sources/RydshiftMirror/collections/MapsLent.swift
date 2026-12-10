// A collection lent mutably to generic code that holds its elements otherwise: a copy of it, each
// element crossed, which the original takes back, each crossed back, as the call ends and with it
// the borrow. What generic code gives back of the copy, a tree's entry or a heap's guard, is the
// same of the original once it took the copy back.

extension VecDeque {
    public func lent<Lent>(_ each: (Held) -> Lent, _ back: @escaping (Lent) -> Held) -> VecDeque<Lent> {
        crossed(each)
    }

    public func takeBack<Lent>(_ lent: VecDeque<Lent>, _ back: (Lent) -> Held) {
        swap(with: lent.crossed(back))
    }
}

extension LinkedList {
    public func lent<Lent>(_ each: (Held) -> Lent, _ back: @escaping (Lent) -> Held) -> LinkedList<Lent> {
        crossed(each)
    }

    public func takeBack<Lent>(_ lent: LinkedList<Lent>, _ back: (Lent) -> Held) {
        swap(with: lent.crossed(back))
    }
}

extension HashSet {
    public func lent<Lent>(_ each: @escaping (Held) -> Lent, _ back: @escaping (Lent) -> Held) -> HashSet<Lent, Hasher> {
        crossed(each, back)
    }

    /// Takes the keys `lent`, its copy, holds, each made by `back`, in the buckets it left them in.
    public func takeBack<Lent>(_ lent: HashSet<Lent, Hasher>, _ back: (Lent) -> Held) {
        map.table.takeBack(lent.map.table) { (entry: (key: Lent, value: ())) -> (key: Held, value: ()) in
            (key: back(entry.key), value: ())
        }
        map.wrote()
    }
}

extension BTreeSet {
    public func lent<Lent>(_ each: @escaping (Held) -> Lent, _ back: @escaping (Lent) -> Held) -> BTreeSet<Lent> {
        crossed(each, back)
    }

    /// Takes the keys `lent`, its copy, holds, each made by `back`, in the shape it left them.
    public func takeBack<Lent>(_ lent: BTreeSet<Lent>, _ back: (Lent) -> Held) {
        map.root = lent.map.root.map { (tree: TreeNode<Lent, ()>) in tree.crossedKeys(back, parent: nil) }
        map.length = lent.map.length
        map.wrote()
    }
}

extension BTreeMap {
    /// A copy of the tree, each value made by `each`, which drops what it drops crossed back by
    /// `back` and keeps the map it was made of.
    public func lent<Lent>(_ each: @escaping (Payload) -> Lent, _ back: @escaping (Lent) -> Payload) -> BTreeMap<MapKey, Lent> {
        let copy = crossed(each, back)
        copy.origin = self
        return copy
    }

    /// Takes the tree `lent`, its copy, holds, each value made by `back`, in the shape the code
    /// left it, and points each entry the code gave back of the copy at this tree.
    public func takeBack<Lent>(_ lent: BTreeMap<MapKey, Lent>, _ back: (Lent) -> Payload) {
        defer { wrote() }
        root = lent.root.map { (tree: TreeNode<MapKey, Lent>) in tree.crossed(back, parent: nil) }
        length = lent.length
        let repointed = lent.repointed
        lent.repointed = []
        for repoint in repointed { repoint() }
    }
}

/// Where a pair or an edge of a tree is: the edge taken from each node down from the root, and the
/// index in the node it ends at, which a tree of the same shape holds the same of.
struct TreePath {
    let edges: [Swift.Int]
    let index: Swift.Int

    init<Key, Payload>(_ handle: TreeHandle<Key, Payload>) {
        var edges: [Swift.Int] = []
        var node = handle.node
        while let parent = node.parent {
            edges.append(node.parentIndex)
            node = parent
        }
        self.edges = edges.reversed()
        index = handle.index
    }

    /// The handle at this path of the tree under `root`.
    func handle<Key, Payload>(in root: TreeNode<Key, Payload>?) -> TreeHandle<Key, Payload>? {
        guard var node = root else { return nil }
        for edge in edges {
            guard let children = node.edges, children.indices.contains(edge) else { return nil }
            node = children[edge]
        }
        return TreeHandle(node: node, index: index)
    }
}

extension BinaryHeap {
    /// A copy of the heap, each element made by `each`, comparing what it holds crossed back by
    /// `back`, which keeps the heap it was made of.
    public func lent<Lent>(_ each: @escaping (Held) -> Lent, _ back: @escaping (Lent) -> Held) -> BinaryHeap<Lent> {
        let copy = crossed(each, back)
        copy.origin = self
        return copy
    }

    /// Takes the elements `lent`, its copy, holds, each made by `back`, in the order it left them.
    public func takeBack<Lent>(_ lent: BinaryHeap<Lent>, _ back: (Lent) -> Held) {
        data.takeBack(lent.data, back)
    }
}

extension PeekMut {
    /// `PeekMut<T>` given back by generic code that holds the heap's elements otherwise: the guard
    /// of the same heap where this one is of a copy lent of it, holding what this one set aside
    /// crossed back, or a view of this one.
    public func givenBack<Other>(_ toward: @escaping (Element) -> Other, _ back: @escaping (Other) -> Element) -> PeekMut<Other> {
        guard viewed == nil, let origin = heap.origin as? BinaryHeap<Other> else {
            return crossed(toward, back)
        }
        let made = PeekMut<Other>(origin)
        made.setAside = setAside.map { (whole: [Element]) in whole.map(toward) }
        return made
    }
}

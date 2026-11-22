// A collection lent mutably to generic code that holds its elements otherwise: a copy of it, each
// element crossed, which the original takes back, each crossed back, as the call ends and with it
// the borrow. What generic code gives back of the copy, a tree's entry or a heap's guard, is the
// same of the original once it took the copy back.

extension VecDeque {
    public func lent<Lent>(_ each: (T) -> Lent, _ back: @escaping (Lent) -> T) -> VecDeque<Lent> {
        crossed(each)
    }

    public func takeBack<Lent>(_ lent: VecDeque<Lent>, _ back: (Lent) -> T) {
        swap(with: lent.crossed(back))
    }
}

extension LinkedList {
    public func lent<Lent>(_ each: (T) -> Lent, _ back: @escaping (Lent) -> T) -> LinkedList<Lent> {
        crossed(each)
    }

    public func takeBack<Lent>(_ lent: LinkedList<Lent>, _ back: (Lent) -> T) {
        swap(with: lent.crossed(back))
    }
}

extension HashSet {
    public func lent<Lent>(_ each: @escaping (T) -> Lent, _ back: @escaping (Lent) -> T) -> HashSet<Lent, S> {
        crossed(each, back)
    }

    /// Takes the keys `lent`, its copy, holds, each made by `back`, in the buckets it left them in.
    public func takeBack<Lent>(_ lent: HashSet<Lent, S>, _ back: (Lent) -> T) {
        map.table.takeBack(lent.map.table) { (entry: (key: Lent, value: ())) -> (key: T, value: ()) in
            (key: back(entry.key), value: ())
        }
        map.placing?.written(map)
    }
}

extension BTreeSet {
    public func lent<Lent>(_ each: @escaping (T) -> Lent, _ back: @escaping (Lent) -> T) -> BTreeSet<Lent> {
        crossed(each, back)
    }

    /// Takes the keys `lent`, its copy, holds, each made by `back`, in the shape it left them.
    public func takeBack<Lent>(_ lent: BTreeSet<Lent>, _ back: (Lent) -> T) {
        map.root = lent.map.root.map { (tree: TreeNode<Lent, ()>) in tree.crossedKeys(back, parent: nil) }
        map.length = lent.map.length
        map.placing?.written(map)
    }
}

extension BTreeMap {
    /// A copy of the tree, each value made by `each`, which drops what it drops crossed back by
    /// `back` and keeps the map it was made of.
    public func lent<Lent>(_ each: @escaping (V) -> Lent, _ back: @escaping (Lent) -> V) -> BTreeMap<K, Lent> {
        let copy = crossed(each, back)
        copy.origin = self
        return copy
    }

    /// Takes the tree `lent`, its copy, holds, each value made by `back`, in the shape the code
    /// left it, and points each entry the code gave back of the copy at this tree.
    public func takeBack<Lent>(_ lent: BTreeMap<K, Lent>, _ back: (Lent) -> V) {
        defer { placing?.written(self) }
        root = lent.root.map { (tree: TreeNode<K, Lent>) in tree.crossed(back, parent: nil) }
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

    init<K, V>(_ handle: TreeHandle<K, V>) {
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
    func handle<K, V>(in root: TreeNode<K, V>?) -> TreeHandle<K, V>? {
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
    public func lent<Lent>(_ each: @escaping (T) -> Lent, _ back: @escaping (Lent) -> T) -> BinaryHeap<Lent> {
        let copy = crossed(each, back)
        copy.origin = self
        return copy
    }

    /// Takes the elements `lent`, its copy, holds, each made by `back`, in the order it left them.
    public func takeBack<Lent>(_ lent: BinaryHeap<Lent>, _ back: (Lent) -> T) {
        data.takeBack(lent.data, back)
    }
}

extension PeekMut {
    /// `PeekMut<T>` given back by generic code that holds the heap's elements otherwise: the guard
    /// of the same heap where this one is of a copy lent of it, holding what this one set aside
    /// crossed back, or a view of this one.
    public func givenBack<Other>(_ toward: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> PeekMut<Other> {
        guard viewed == nil, let origin = heap.origin as? BinaryHeap<Other> else {
            return crossed(toward, back)
        }
        let made = PeekMut<Other>(origin)
        made.setAside = setAside.map { (whole: [T]) in whole.map(toward) }
        return made
    }
}

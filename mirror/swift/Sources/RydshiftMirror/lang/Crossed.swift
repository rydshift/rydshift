// A pointer, cell or lock handed to generic code that holds what it points to, or holds, otherwise
// than the caller does: a closure the caller holds as a Swift function that generic code takes as
// an `Owning`. Each is a view of the original that shares its counts, borrows or lock, and reaches
// its value through the conversions both ways.

extension Rc {
    /// `Rc<T>` as generic code holds it: an allocation of what `crossing` makes of this one's
    /// value, whose counts the two share. Rust changes a value behind an `Rc` only where that `Rc`
    /// is its one pointer, so the copy is what any other pointer would read.
    public func crossed<Other, Failure: Swift.Error>(_ crossing: (T) throws(Failure) -> Other) throws(Failure) -> Rc<Other> {
        Rc<Other>(allocation: RcAllocation(try crossing(allocation.value), counts: allocation.counts))
    }
}

extension Weak {
    /// `Weak<T>` as generic code holds it: the same counts, which an upgrade of either reads.
    public func crossed<Other, Failure: Swift.Error>(_ crossing: (T) throws(Failure) -> Other) throws(Failure) -> Weak<Other> {
        guard let allocation else { return Weak<Other>() }
        return Weak<Other>(allocation: RcAllocation(try crossing(allocation.value), counts: allocation.counts))
    }
}

extension Cell {
    /// `Cell<T>` as generic code holds it: what it reads and writes is this cell's, through
    /// `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> Cell<Other> {
        Cell<Other>(placed: MutRef(get: { crossing(self.value) }, set: { (written: Other) in self.value = back(written) }))
    }
}

extension RefCell {
    /// `RefCell<T>` as generic code holds it: its borrows are this cell's, and what it reads and
    /// writes is this cell's, through `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> RefCell<Other> {
        RefCell<Other>(
            placed: MutRef(get: { crossing(self.value) }, set: { (written: Other) in self.value = back(written) }),
            flag: flag)
    }
}

extension Mutex {
    /// `Mutex<T>` as generic code holds it: its lock and poison flag are this mutex's, and what it
    /// reads and writes is this mutex's, through `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> Mutex<Other> {
        Mutex<Other>(
            placed: MutRef(get: { crossing(self.value) }, set: { (written: Other) in self.value = back(written) }),
            state: state)
    }
}

extension RwLock {
    /// `RwLock<T>` as generic code holds it: its lock and poison flag are this lock's, and what it
    /// reads and writes is this lock's, through `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> RwLock<Other> {
        RwLock<Other>(
            placed: MutRef(get: { crossing(self.value) }, set: { (written: Other) in self.value = back(written) }),
            state: state)
    }
}

extension OnceCell {
    /// `OnceCell<T>` or `OnceLock<T>` as generic code holds it: what it reads and sets is this
    /// cell's, through `crossing` and `back`.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> OnceCell<Other> {
        OnceCell<Other>(
            placed: MutRef(
                get: { self.slot.map(crossing) },
                set: { (written: Other?) in self.slot = written.map(back) }),
            kind: kind)
    }
}

extension MutSlice {
    /// `&mut [T]` as generic code holds it: each element read is this slice's crossed, and each
    /// written is crossed back into this slice's place.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> MutSlice<Other> {
        let source = self
        return MutSlice<Other>(
            .slice(MutRef(
                get: { ArraySlice(source.shared.map(crossing)) },
                set: { (written: ArraySlice<Other>) in
                    for (offset, element) in written.enumerated() { source[offset] = back(element) }
                })),
            0, count)
    }
}

extension LinkedList {
    /// The list as generic code holds it: each element as that side holds the element's type, in
    /// the same order.
    public func crossed<Crossed, Failure: Swift.Error>(_ each: (T) throws(Failure) -> Crossed) throws(Failure) -> LinkedList<Crossed> {
        let crossed = LinkedList<Crossed>()
        for element in elements { crossed.pushBack(try each(element)) }
        return crossed
    }
}

extension BTreeMap {
    /// The map as generic code holds it: each value as that side holds the value's type, in the
    /// same place of a tree of the same shape, dropped as the original's would be.
    public func crossed<Crossed>(_ each: @escaping (V) -> Crossed, _ back: @escaping (Crossed) -> V) -> BTreeMap<K, Crossed> {
        let crossed = BTreeMap<K, Crossed>(
            compare, EntryDrops(key: drops.key, value: crossedDrop(drops.value, back)))
        crossed.root = root.map { (tree: TreeNode<K, V>) in tree.crossed(each, parent: nil) }
        crossed.length = length
        return crossed
    }
}

/// What drops a value as generic code holds it: `dropping` of it crossed back, if anything drops.
private func crossedDrop<V, Crossed>(
    _ dropping: ((V) throws(Panic) -> Void)?, _ back: @escaping (Crossed) -> V
) -> ((Crossed) throws(Panic) -> Void)? {
    guard let dropping else { return nil }
    return { (value: Crossed) throws(Panic) in try dropping(back(value)) }
}

extension TreeNode {
    /// This node and those under it, each value crossed by `each`, under `parent`.
    func crossed<Crossed>(_ each: (V) -> Crossed, parent: TreeNode<K, Crossed>?) -> TreeNode<K, Crossed> {
        let crossed = TreeNode<K, Crossed>(height: height)
        crossed.keys = keys
        crossed.values = values.map(each)
        crossed.parent = parent
        crossed.parentIndex = parentIndex
        crossed.edges = edges.map { (children: [TreeNode<K, V>]) in
            children.map { (child: TreeNode<K, V>) in child.crossed(each, parent: crossed) }
        }
        return crossed
    }
}

extension Cow {
    /// The `Cow` as generic code holds it: what it borrows, or what it owns, as that side holds
    /// the one it holds.
    public func crossed<OtherB, OtherO, Failure: Swift.Error>(
        _ borrowed: (B) throws(Failure) -> OtherB, _ owned: (O) throws(Failure) -> OtherO
    ) throws(Failure) -> Cow<OtherB, OtherO> {
        switch self {
        case .Borrowed(let held): return .Borrowed(try borrowed(held))
        case .Owned(let held): return .Owned(try owned(held))
        }
    }
}

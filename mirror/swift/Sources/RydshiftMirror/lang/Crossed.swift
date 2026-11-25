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
        if let source = placing?.source as? LinkedList<Crossed> { return source }
        let crossed = LinkedList<Crossed>()
        for element in elements { crossed.pushBack(try each(element)) }
        return crossed
    }
}

extension BTreeMap {
    /// The map as generic code holds it: each value as that side holds the value's type, in the
    /// same place of a tree of the same shape, dropped as the original's would be. A view of
    /// another's place crossed back is that map, which holds each of its changes.
    public func crossed<Crossed>(_ each: @escaping (V) -> Crossed, _ back: @escaping (Crossed) -> V) -> BTreeMap<K, Crossed> {
        if let source = placing?.source as? BTreeMap<K, Crossed> { return source }
        let crossed = BTreeMap<K, Crossed>(
            compare, EntryDrops(key: drops.key, value: crossedDrop(drops.value, back)))
        crossed.root = root.map { (tree: TreeNode<K, V>) in tree.crossed(each, parent: nil) }
        crossed.length = length
        return crossed
    }
}

/// What drops a value as generic code holds it: `dropping` of it crossed back, if anything drops.
func crossedDrop<V, Crossed>(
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

// A guard crossing to the side that holds what it guards otherwise: the same borrow or lock, its
// value read and written through the crossing each way, released as the original is.

extension Ref {
    public func crossed<Other>(_ crossing: @escaping (T) -> Other) -> Ref<Other> {
        let read = read
        return Ref<Other>(read: { crossing(read()) }, retain: retain, release: release)
    }
}

extension RefMut {
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> RefMut<Other> {
        RefMut<Other>(place: crossedPlace(place, crossing, back), release: release)
    }
}

extension MutexGuard {
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> MutexGuard<Other> {
        MutexGuard<Other>(owner: owner.crossed(crossing, back), panicking: panicking)
    }
}

extension RwLockReadGuard {
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> RwLockReadGuard<Other> {
        RwLockReadGuard<Other>(owner: owner.crossed(crossing, back), reader: reader)
    }
}

extension RwLockWriteGuard {
    public func crossed<Other>(_ crossing: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> RwLockWriteGuard<Other> {
        RwLockWriteGuard<Other>(owner: owner.crossed(crossing, back), panicking: panicking)
    }
}

extension BTreeMap {
    /// The map moved to the side that holds its keys as `toward` makes them: each in the same
    /// place of a tree of the same shape, which the order of the keys they are made of, read
    /// through `back`, keeps. A view of another's place crossed back is that map.
    public func crossedKeys<Other>(_ toward: @escaping (K) -> Other, _ back: @escaping (Other) -> K) -> BTreeMap<Other, V> {
        if let source = placing?.source as? BTreeMap<Other, V> { return source }
        let compare = compare
        let crossed = BTreeMap<Other, V>(
            { (key: Other, other: Other) throws(Panic) in try compare(back(key), back(other)) },
            EntryDrops(key: crossedDrop(drops.key, back), value: drops.value))
        crossed.root = root.map { (tree: TreeNode<K, V>) in tree.crossedKeys(toward, parent: nil) }
        crossed.length = length
        return crossed
    }
}

extension TreeNode {
    /// This node and those under it, each key crossed by `toward`, under `parent`.
    func crossedKeys<Other>(_ toward: (K) -> Other, parent: TreeNode<Other, V>?) -> TreeNode<Other, V> {
        let crossed = TreeNode<Other, V>(height: height)
        crossed.keys = keys.map(toward)
        crossed.values = values
        crossed.parent = parent
        crossed.parentIndex = parentIndex
        crossed.edges = edges.map { (children: [TreeNode<K, V>]) in
            children.map { (child: TreeNode<K, V>) in child.crossedKeys(toward, parent: crossed) }
        }
        return crossed
    }
}

extension BTreeSet {
    /// The set moved to the side that holds its values as `toward` makes them.
    public func crossed<Other>(_ toward: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> BTreeSet<Other> {
        BTreeSet<Other>(map.crossedKeys(toward, back))
    }
}

extension Vec {
    /// The copy of the vector lent mutably to the side that holds its elements as `each` makes
    /// them, which `takeBack` takes back once the borrow ends.
    public func lent<Lent>(_ each: (T) -> Lent) -> Vec<Lent> {
        Vec<Lent>(elements: elements.map(each), growth: growth, cap: cap)
    }

    /// Takes back what `lent`, its copy, holds once the borrow ends, each element made by `back`.
    public func takeBack<Lent>(_ lent: Vec<Lent>, _ back: (Lent) -> T) {
        elements = lent.elements.map(back)
        growth = lent.growth
        cap = lent.cap
    }
}

extension BinaryHeap {
    /// The heap moved to the side that holds its elements as `toward` makes them: each where it
    /// was, which the comparisons of the elements they are made of, read through `back`, keep.
    public func crossed<Other>(_ toward: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> BinaryHeap<Other> {
        if let source = source as? BinaryHeap<Other> { return source }
        let (le, ge, lt) = (le, ge, lt)
        return BinaryHeap<Other>(
            data.lent(toward),
            { (value: Other, other: Other, location: Location) throws(Panic) in try le(back(value), back(other), location) },
            { (value: Other, other: Other, location: Location) throws(Panic) in try ge(back(value), back(other), location) },
            { (value: Other, other: Other, location: Location) throws(Panic) in try lt(back(value), back(other), location) })
    }
}

extension LazyCell {
    /// `LazyCell<T, F>` or `LazyLock<T, F>` as generic code holds it: its value crossed, and one not
    /// yet made made by forcing this cell, which then holds it too, and dropping what this cell's
    /// closure owns where it is dropped unforced.
    public func crossed<Other>(_ crossing: @escaping (T) -> Other) -> LazyCell<Other> {
        switch state {
        case .initialized(let value):
            return LazyCell<Other>(state: .initialized(crossing(value)), kind: kind)
        case .poisoned:
            return LazyCell<Other>(state: .poisoned, kind: kind)
        case .uninit(let maker):
            let forced = { () throws(Panic) -> Other in crossing(try self.force()) }
            let made = maker.owning.map { (owning: Owning<T>) in
                CellMaker<Other>(owning.adapted { (_: Owning<T>) in forced })
            }
            return LazyCell<Other>(made ?? CellMaker<Other>(forced), kind: kind)
        }
    }
}

// The places a range of a tree or a deque lends, those of the values `get_disjoint_mut` lends, and
// a set whose elements are the places of another's, which an operation on two sets walks where it
// lends its elements' places.

extension BTreeMap {
    /// `range` and `range_mut`, each key and value as `keyPart` and `valuePart` make it of its
    /// place.
    public func rangePlaced<
        Query, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness, KeyPart, ValuePart
    >(
        _ start: Bound<Query>, _ end: Bound<Query>, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ searching: Searching.Type, _ borrowing: Borrowing.Type, _ row: NodeRow,
        _ keyPart: (MutRef<MapKey>) -> KeyPart, _ valuePart: (MutRef<Payload>) -> ValuePart
    ) throws(Panic) -> Listed<(KeyPart, ValuePart)>
    where
        Ordered.Value == Query, Ordered.Other == Query, Comparing.Value == Query, Comparing.Other == Query,
        Searching.Value == Query, Borrowing.Value == MapKey, Borrowing.Borrowed == Query
    {
        let handles = try rangedHandles(start, end, .map, ordered, comparing, searching, borrowing)
        return Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in
            (keyPart(rowKeyPlace(kv, row)), valuePart(rowValuePlace(kv, row)))
        }, counted: false)
    }
}

extension BTreeSet {
    /// `range`, of the place of each element.
    public func rangePlaced<
        Query, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Query>, _ end: Bound<Query>, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ searching: Searching.Type, _ borrowing: Borrowing.Type, _ row: NodeRow
    ) throws(Panic) -> Listed<MutRef<Held>>
    where
        Ordered.Value == Query, Ordered.Other == Query, Comparing.Value == Query, Comparing.Other == Query,
        Searching.Value == Query, Borrowing.Value == Held, Borrowing.Borrowed == Query
    {
        let handles = try map.rangedHandles(start, end, .set, ordered, comparing, searching, borrowing)
        return Listed(handles.map { (kv: TreeHandle<Held, ()>) in map.rowKeyPlace(kv, row) }, counted: false)
    }

    /// A set of the same shape whose elements are the places of this one's, compared as this one
    /// compares what lies there.
    public func elementsPlaced(_ row: NodeRow) -> BTreeSet<MutRef<Held>> {
        let compare = map.compare
        let made = BTreeMap<MutRef<Held>, ()>(
            { (sought: MutRef<Held>, stored: MutRef<Held>) throws(Panic) in try compare(sought.value, stored.value) },
            .none)
        made.root = map.root.map { (tree: TreeNode<Held, ()>) in placedKeys(tree, row, parent: nil) }
        made.length = map.length
        return BTreeSet<MutRef<Held>>(made)
    }

    /// `node` and those under it, each key the place where it lies, under `parent`.
    private func placedKeys(
        _ node: TreeNode<Held, ()>, _ row: NodeRow, parent: TreeNode<MutRef<Held>, ()>?
    ) -> TreeNode<MutRef<Held>, ()> {
        let made = TreeNode<MutRef<Held>, ()>(height: node.height)
        made.keys = node.keys.indices.map { (index: Swift.Int) in
            map.rowKeyPlace(TreeHandle(node: node, index: index), row)
        }
        made.values = node.values
        made.parent = parent
        made.parentIndex = node.parentIndex
        made.edges = node.edges.map { (edges: [TreeNode<Held, ()>]) in
            edges.map { (child: TreeNode<Held, ()>) in placedKeys(child, row, parent: made) }
        }
        return made
    }
}

extension HashMap {
    /// `get_disjoint_mut`, of the place where each key's value lies.
    public func getDisjointPlaced<
        Query, Borrowing: BorrowWitness, Hashing: HashWitness,
        Comparing: PartialEqWitness, Building: BuildHasherWitness
    >(
        _ keys: [Query], _ borrowing: Borrowing.Type, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ building: Building.Type, _ row: EntryRow
    ) throws(Panic) -> [MutRef<Payload>?]
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Hashing.Value == Query,
        Comparing.Value == Query, Comparing.Other == Query, Building.Value == Hasher
    {
        try disjoint(keys, borrowing, hashing, comparing, building)
            .map { (found: Swift.Int?) in found.map { (bucket: Swift.Int) in rowValuePlace(bucket, row) } }
    }
}

extension HashSet {
    /// A set of the same buckets whose elements are the places of this one's, hashed and compared
    /// as this one hashes and compares what lies there.
    public func elementsPlaced(_ row: EntryRow) -> HashSet<MutRef<Held>, Hasher> {
        let (hashOf, keyEq) = (map.hashOf, map.keyEq)
        let table = map.table.mappedBuckets { (bucket: Swift.Int, _: (key: Held, value: ())) in
            (key: map.rowKeyPlace(bucket, row), value: ())
        }
        return HashSet<MutRef<Held>, Hasher>(HashMap<MutRef<Held>, (), Hasher>(
            map.state,
            { (key: MutRef<Held>) throws(Panic) -> UInt64 in try hashOf(key.value) },
            { (key: MutRef<Held>, other: MutRef<Held>, location: Location) throws(Panic) -> Swift.Bool in
                try keyEq(key.value, other.value, location)
            },
            table))
    }
}

extension RawTable {
    /// The table of the same buckets, each item made by `each` of its bucket and the item in it.
    func mappedBuckets<Mapped>(_ each: (Swift.Int, Element) -> Mapped) -> RawTable<Mapped> {
        let slots = self.slots.enumerated().map { (slot: (offset: Swift.Int, element: Element?)) in
            slot.element.map { (item: Element) in each(slot.offset, item) }
        }
        return RawTable<Mapped>(
            group, itemSize, bucketMask, ctrl, slots, items: items, growthLeft: growthLeft, inserted: inserted)
    }
}

extension VecDeque {
    /// `range` and `range_mut`, of the place of each element where it lies.
    public func rangePlaced<Bounds: SliceBounds>(_ bounds: Bounds, _ row: ElementRow) throws(Panic) -> Elements<MutRef<Held>> {
        let positions = try bounds.positions(count, at: StdLocations.current.collections.vecDequeSliceRanges)
        return dequeIterator(
            positions.map { (index: Swift.Int) in placedElement(index, row) }, positions.lowerBound, positions.upperBound)
    }
}

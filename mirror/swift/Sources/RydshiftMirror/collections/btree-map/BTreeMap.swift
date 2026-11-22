/// `BTreeMap`, over a port of Rust's B-tree (`tree/`): a key is compared with the keys a search in
/// Rust's tree of the same shape compares it with, in the same order, so a key type's `cmp` is
/// called exactly as Rust calls it. The map is made with how its keys compare, as only its
/// construction is handed their impl, and with what drops them where either has a destructor.
public final class BTreeMap<K, V> {
    var root: TreeNode<K, V>? = nil
    var length = 0
    /// How a key sought compares with a stored one: Rust's `key.cmp(stored)`.
    let compare: TreeCompare<K>
    let drops: EntryDrops<K, V>
    /// The map a copy lent to generic code was made of, and what points each entry it gave back
    /// at the same pair or edge of that map once the map takes the copy back (`MapsLent.swift`).
    var origin: AnyObject?
    var repointed: [() -> Void] = []
    /// Where the map is a view of another's place (`placed`): what makes each of its changes that
    /// map's too, however the change ends. Any other map holds none, and a change of it costs only
    /// the test of this (`Placing.swift`).
    let placing: Placing<BTreeMap<K, V>>?

    init(_ compare: @escaping TreeCompare<K>, _ drops: EntryDrops<K, V>, placing: Placing<BTreeMap<K, V>>? = nil) {
        self.compare = compare
        self.drops = drops
        self.placing = placing
    }

    /// `BTreeMap::new`.
    public static func new<Ordered: OrdWitness>(
        _ ordered: Ordered.Type, _ drops: EntryDrops<K, V> = .none
    ) -> BTreeMap<K, V> where Ordered.Value == K {
        BTreeMap({ (sought: K, stored: K) throws(Panic) in try Ordered.cmp(sought, stored) }, drops)
    }

    /// An empty map that compares and drops as this one does.
    func emptied() -> BTreeMap<K, V> { BTreeMap(compare, drops) }

    /// Searches for `key`; a comparison that panics runs `unwound` as it unwinds.
    func searching(_ key: K, _ unwound: () throws(Panic) -> Void) throws(Panic) -> TreeFound<K, V>? {
        do {
            return try search(key)
        } catch let panic {
            Panics.unwinding(panic, unwound)
            throw panic
        }
    }

    /// The pairs right of `from` up to the edge `to`, in order.
    static func between(_ from: TreeHandle<K, V>, _ to: TreeHandle<K, V>?) -> [TreeHandle<K, V>] {
        var found: [TreeHandle<K, V>] = []
        var edge = from
        while to.map({ (end: TreeHandle<K, V>) in !edge.same(end) }) ?? true {
            guard let kv = edge.nextKv() else { break }
            found.append(kv)
            edge = kv.nextLeafEdge()
        }
        return found
    }

    /// Every pair of the map, in order.
    var handles: [TreeHandle<K, V>] {
        root.map { (tree: TreeNode<K, V>) in BTreeMap.between(tree.firstLeafEdge(), nil) } ?? []
    }

    var pairs: [(K, V)] {
        handles.map { (kv: TreeHandle<K, V>) in (kv.key, kv.value) }
    }

    /// The place of the value of `kv`, a write through which a view makes its source's too.
    func place(_ kv: TreeHandle<K, V>) -> MutRef<V> {
        guard let placing else {
            return MutRef(get: { kv.node.values[kv.index] }, set: { (written: V) in kv.node.values[kv.index] = written })
        }
        return MutRef(
            get: { kv.node.values[kv.index] },
            set: { [self] (written: V) in
                kv.node.values[kv.index] = written
                placing.written(self)
            })
    }

    /// The pair of `key`, or the leaf edge it would go at; nil for a map with no tree yet.
    func search(_ key: K) throws(Panic) -> TreeFound<K, V>? {
        guard let root else { return nil }
        return try root.searchTree(key, compare)
    }

    func found(_ key: K) throws(Panic) -> TreeHandle<K, V>? {
        guard case .kv(let kv) = try search(key) else { return nil }
        return kv
    }

    func foundBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> TreeHandle<K, V>?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
        guard let root else { return nil }
        let result = try root.searchTree(key) { (sought: Q, stored: K) throws(Panic) in
            try Ordered.cmp(sought, try Borrowing.borrow(stored))
        }
        guard case .kv(let kv) = result else { return nil }
        return kv
    }

    /// Inserts a pair at the leaf edge `edge`, or into a new root where there is no tree.
    @discardableResult
    func insert(at edge: TreeHandle<K, V>?, _ key: K, _ value: V) -> TreeHandle<K, V> {
        length += 1
        guard let edge, root != nil else {
            let leaf = TreeNode<K, V>(height: 0)
            root = leaf
            return leaf.push(key, value)
        }
        return edge.insertRecursing(key, value) { (split: TreeSplit<K, V>) in
            let grown = split.left.pushInternalLevel()
            grown.push(split.key, split.value, split.right)
            root = grown
        }
    }

    /// Removes the pair `kv`, and says where the leaf edge it leaves is.
    func remove(at kv: TreeHandle<K, V>) -> TreeRemoved<K, V> {
        var emptied = false
        let removed = kv.removeKvTracking { emptied = true }
        length -= 1
        if emptied, let tree = root { root = tree.popInternalLevel() }
        return removed
    }

    /// Inserts the pair, or replaces the value of an equal key, which keeps its key: the key given
    /// is dropped when the entry is made, before the value is set, and a panic of that drop drops
    /// the value as it unwinds. A comparison that panics drops the key given, then the value.
    public func insert(_ key: K, _ value: V) throws(Panic) -> V? {
        defer { placing?.written(self) }
        let found = try searching(key) { () throws(Panic) in try drops.dropPair(key, value) }
        switch found {
        case .kv(let kv):
            do {
                try drops.dropKey(key)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try drops.dropValue(value) }
                throw panic
            }
            let previous = kv.value
            kv.node.values[kv.index] = value
            return previous
        case .edge(let edge):
            insert(at: edge, key, value)
            return nil
        case nil:
            insert(at: nil, key, value)
            return nil
        }
    }

    public func get(_ key: K) throws(Panic) -> V? { try found(key)?.value }

    public func getBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> V?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
        try foundBorrowed(key, borrowing, ordered)?.value
    }

    public func getKeyValueBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> (K, V)?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
        try foundBorrowed(key, borrowing, ordered).map { (kv: TreeHandle<K, V>) in (kv.key, kv.value) }
    }

    public func getKeyValue(_ key: K) throws(Panic) -> (K, V)? {
        try found(key).map { (kv: TreeHandle<K, V>) in (kv.key, kv.value) }
    }

    public func getMut(_ key: K) throws(Panic) -> MutRef<V>? { try found(key).map(place) }

    public func getMutBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> MutRef<V>?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
        try foundBorrowed(key, borrowing, ordered).map(place)
    }

    public func containsKey(_ key: K) throws(Panic) -> Swift.Bool { try found(key) != nil }

    public func containsKeyBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
        try foundBorrowed(key, borrowing, ordered) != nil
    }

    /// `Index` by a key the map's keys borrow as, which there must be.
    public func indexBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type, at location: Location
    ) throws(Panic) -> V
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
        guard let kv = try foundBorrowed(key, borrowing, ordered) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return kv.value
    }

    public func index(_ key: K, at location: Location) throws(Panic) -> V {
        guard let kv = try found(key) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return kv.value
    }

    public func removeEntry(_ key: K) throws(Panic) -> (K, V)? {
        defer { placing?.written(self) }
        guard let kv = try found(key) else { return nil }
        let removed = remove(at: kv)
        return (removed.key, removed.value)
    }

    public func removeEntryBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> (K, V)?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
        defer { placing?.written(self) }
        guard let kv = try foundBorrowed(key, borrowing, ordered) else { return nil }
        let removed = remove(at: kv)
        return (removed.key, removed.value)
    }

    public func removeBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> V?
    where Borrowing.Value == K, Borrowing.Borrowed == Q, Ordered.Value == Q {
        guard let removed = try removeEntryBorrowed(key, borrowing, ordered) else { return nil }
        try drops.dropKey(removed.0)
        return removed.1
    }

    /// Removes the pair of `key`, dropping its key, and gives back its value. A key whose
    /// destructor panics loses the value with it, as Rust's closure that drops it loses its return.
    public func remove(_ key: K) throws(Panic) -> V? {
        guard let removed = try removeEntry(key) else { return nil }
        try drops.dropKey(removed.0)
        return removed.1
    }

    public var len: Swift.UInt { Swift.UInt(length) }
    public var isEmpty: Swift.Bool { length == 0 }

    /// The pairs in the order dropping the map drops them.
    var dropOrder: [(K, V)] { root?.pairsInDropOrder() ?? [] }

    /// Empties the map, dropping its pairs as dropping the map does.
    public func clear() throws(Panic) {
        defer { placing?.written(self) }
        let taken = dropOrder
        root = nil
        length = 0
        try drops.dropPairs(taken)
    }

    /// The map's drop, which drops its pairs as `clear` does.
    public func drop() throws(Panic) { try clear() }

    /// Forgets every pair without dropping one, for what moves them elsewhere.
    func forget() {
        root = nil
        length = 0
    }

    public func keys() -> Listed<K> { Listed(handles.map { (kv: TreeHandle<K, V>) in kv.key }) }
    public func values() -> Listed<V> { Listed(handles.map { (kv: TreeHandle<K, V>) in kv.value }) }
    public func valuesMut() -> Listed<MutRef<V>> { Listed(handles.map(place)) }
    public func iter() -> Listed<(K, V)> { Listed(pairs) }

    public func iterMut() -> Listed<(K, MutRef<V>)> {
        Listed(handles.map { (kv: TreeHandle<K, V>) in (kv.key, place(kv)) })
    }

    /// The map turned into an iterator of its pairs, which leaves it empty and drops the pairs
    /// it still holds as it drops.
    public func intoIter() -> TreeIntoIter<(K, V)> {
        defer { placing?.written(self) }
        let taken = TreeIntoIter(pairs)
        forget()
        guard drops.key != nil || drops.value != nil else { return taken }
        return taken.dropping { (pair: (K, V)) throws(Panic) in try self.drops.dropPair(pair.0, pair.1) }
    }

    /// Removes the pairs `keep` says not to keep, front to back, as `extract_if` over the whole
    /// map does, and drops each as it goes. A panic of `keep` or of a destructor stops it there.
    func extracting(_ keep: (TreeHandle<K, V>) throws(Panic) -> Swift.Bool) throws(Panic) {
        defer { placing?.written(self) }
        guard let tree = root else { return }
        var edge = tree.firstLeafEdge()
        while let kv = edge.nextKv() {
            if try keep(kv) {
                edge = kv.nextLeafEdge()
            } else {
                let removed = remove(at: kv)
                edge = removed.position
                try drops.dropPair(removed.key, removed.value)
            }
        }
    }

    public func retain(_ keep: (K, MutRef<V>) throws(Panic) -> Swift.Bool) throws(Panic) {
        try extracting { (kv: TreeHandle<K, V>) throws(Panic) in try keep(kv.key, place(kv)) }
    }

    /// `retain` of values that are objects, which a `&mut` of is the object.
    public func retainObjects(_ keep: (K, V) throws(Panic) -> Swift.Bool) throws(Panic) {
        try extracting { (kv: TreeHandle<K, V>) throws(Panic) in try keep(kv.key, kv.value) }
    }

    /// Inserts each pair in turn by a `for_each`; one whose key is there replaces its value,
    /// which is dropped. The iterator is dropped once it is done, and as a panic unwinds.
    public func extend(_ items: Iter<(K, V)>) throws(Panic) {
        try items.owning { () throws(Panic) in
            try items.forEach({ (pair: (K, V)) throws(Panic) in
                if let previous = try insert(pair.0, pair.1) { try drops.dropValue(previous) }
            }, at: StdLocations.current.iterators.btreeMapExtendForEach)
        }
        try items.drop()
    }

    /// The pairs in the bounds. Ends that are both excluded and equal, by `PartialEq::eq`, panic,
    /// then a start past the end, as `PartialOrd::gt` of the bounds says; then the tree is
    /// searched for both ends at once, comparing nothing once they part.
    public func range<
        Q, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Q>, _ end: Bound<Q>, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> Listed<(K, V)>
    where
        Ordered.Value == Q, Ordered.Other == Q, Comparing.Value == Q, Comparing.Other == Q,
        Searching.Value == Q, Borrowing.Value == K, Borrowing.Borrowed == Q
    {
        try ranged(start, end, .map, ordered, comparing, searching, borrowing)
    }

    /// `range_mut`: the same pairs, each value lent mutably.
    public func rangeMut<
        Q, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Q>, _ end: Bound<Q>, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> Listed<(K, MutRef<V>)>
    where
        Ordered.Value == Q, Ordered.Other == Q, Comparing.Value == Q, Comparing.Other == Q,
        Searching.Value == Q, Borrowing.Value == K, Borrowing.Borrowed == Q
    {
        let handles = try rangedHandles(start, end, .map, ordered, comparing, searching, borrowing)
        return Listed(handles.map { (kv: TreeHandle<K, V>) in (kv.key, place(kv)) }, counted: false)
    }

    /// `range` of the map, or of the set it holds the elements of, whose name a panic says, at
    /// the sites Rust's search panics at for each.
    func ranged<
        Q, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Q>, _ end: Bound<Q>, _ collection: RangedCollection, _ ordered: Ordered.Type,
        _ comparing: Comparing.Type, _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> Listed<(K, V)>
    where
        Ordered.Value == Q, Ordered.Other == Q, Comparing.Value == Q, Comparing.Other == Q,
        Searching.Value == Q, Borrowing.Value == K, Borrowing.Borrowed == Q
    {
        let handles = try rangedHandles(start, end, collection, ordered, comparing, searching, borrowing)
        return Listed(handles.map { (kv: TreeHandle<K, V>) in (kv.key, kv.value) }, counted: false)
    }

    /// The pairs in the bounds, where they are in the tree.
    func rangedHandles<
        Q, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Q>, _ end: Bound<Q>, _ collection: RangedCollection, _ ordered: Ordered.Type,
        _ comparing: Comparing.Type, _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> [TreeHandle<K, V>]
    where
        Ordered.Value == Q, Ordered.Other == Q, Comparing.Value == Q, Comparing.Other == Q,
        Searching.Value == Q, Borrowing.Value == K, Borrowing.Borrowed == Q
    {
        // A map that has never held a pair has no tree, and its range checks nothing.
        guard let tree = root else { return [] }
        if case .Excluded(let low) = start, case .Excluded(let high) = end,
            try Comparing.eq(low, high, at: StdLocations.current.collections.btreeRangeEqualCompare)
        {
            try Panics.raise(
                "range start and end are equal and excluded in \(collection.name)",
                at: collection.equalExcluded)
        }
        if let low = BTreeMap.endKey(start), let high = BTreeMap.endKey(end),
            try Ordered.gt(low, high, at: StdLocations.current.collections.btreeRangeGreaterCompare)
        {
            try Panics.raise(
                "range start is greater than range end in \(collection.name)",
                at: collection.reversed)
        }
        let compareBound = { (sought: Q, stored: K) throws(Panic) in
            try Searching.cmp(sought, Borrowing.borrow(stored))
        }
        guard let edges = try tree.leafEdgesSpanning(
            BTreeMap.searchBound(start), BTreeMap.searchBound(end), compareBound)
        else { return [] }
        let (front, back) = edges
        return BTreeMap.between(front, back)
    }

    static func endKey<Q>(_ bound: Bound<Q>) -> Q? {
        switch bound {
        case .Included(let key), .Excluded(let key): key
        case .Unbounded: nil
        }
    }

    /// What the tree is searched for at one end of a range.
    static func searchBound<Q>(_ bound: Bound<Q>) -> SearchBound<Q> {
        switch bound {
        case .Included(let key): .included(key)
        case .Excluded(let key): .excluded(key)
        case .Unbounded: .allIncluded
        }
    }

    func firstKv() -> TreeHandle<K, V>? {
        guard let tree = root else { return nil }
        let edge = tree.firstLeafEdge()
        return edge.index < edge.node.len ? edge : nil
    }

    func lastKv() -> TreeHandle<K, V>? {
        root?.lastLeafEdge().nextBackKv()
    }

    public func firstKeyValue() -> (K, V)? { firstKv().map { (kv: TreeHandle<K, V>) in (kv.key, kv.value) } }
    public func lastKeyValue() -> (K, V)? { lastKv().map { (kv: TreeHandle<K, V>) in (kv.key, kv.value) } }

    public func popFirst() -> (K, V)? {
        defer { placing?.written(self) }
        guard let kv = firstKv() else { return nil }
        let removed = remove(at: kv)
        return (removed.key, removed.value)
    }

    public func popLast() -> (K, V)? {
        defer { placing?.written(self) }
        guard let kv = lastKv() else { return nil }
        let removed = remove(at: kv)
        return (removed.key, removed.value)
    }

    /// Moves the pairs from `key` on into a new map.
    public func splitOff(_ key: K) throws(Panic) -> BTreeMap<K, V> {
        defer { placing?.written(self) }
        let upper = emptied()
        guard let tree = root, length > 0 else { return upper }
        let total = length
        let (left, right) = try tree.splitOff(key, compare)
        root = left
        upper.root = right
        upper.length = right.countPairs()
        length = total - upper.length
        return upper
    }

    /// `mem::replace` of the map a `&mut` is, and an assignment through one.
    public func replace(with other: BTreeMap<K, V>) -> BTreeMap<K, V> {
        defer { placing?.written(self) }
        let old = emptied()
        old.root = root
        old.length = length
        root = other.root
        length = other.length
        return old
    }

    /// `mem::swap` of two maps.
    public func swap(with other: BTreeMap<K, V>) {
        if self === other { return }
        let held = replace(with: other)
        _ = other.replace(with: held)
    }
}

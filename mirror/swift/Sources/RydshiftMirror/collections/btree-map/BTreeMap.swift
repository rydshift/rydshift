/// `BTreeMap`, over a port of Rust's B-tree (`tree/`): a key is compared with the keys a search in
/// Rust's tree of the same shape compares it with, in the same order, so a key type's `cmp` is
/// called exactly as Rust calls it. The map is made with how its keys compare, as only its
/// construction is handed their impl, and with what drops them where either has a destructor.
public final class BTreeMap<MapKey, Payload> {
    var root: TreeNode<MapKey, Payload>? = nil
    var length = 0
    /// How a key sought compares with a stored one: Rust's `key.cmp(stored)`.
    let compare: TreeCompare<MapKey>
    let drops: EntryDrops<MapKey, Payload>
    /// The map a copy lent to generic code was made of, and what points each entry it gave back
    /// at the same pair or edge of that map once the map takes the copy back (`MapsLent.swift`).
    var origin: AnyObject?
    var repointed: [() -> Void] = []
    /// Where the map is a view of another's place (`placed`): what makes each of its changes that
    /// map's too, however the change ends. Any other map holds none, and a change of it costs only
    /// the test of this (`Placing.swift`).
    let placing: Placing<BTreeMap<MapKey, Payload>>?
    /// Where the map is the source of views: what makes each hold its pairs again.
    var viewers: Viewers? = nil

    init(_ compare: @escaping TreeCompare<MapKey>, _ drops: EntryDrops<MapKey, Payload>, placing: Placing<BTreeMap<MapKey, Payload>>? = nil) {
        self.compare = compare
        self.drops = drops
        self.placing = placing
    }

    /// `BTreeMap::new`.
    public static func new<Ordered: OrdWitness>(
        _ ordered: Ordered.Type, _ drops: EntryDrops<MapKey, Payload> = .none
    ) -> BTreeMap<MapKey, Payload> where Ordered.Value == MapKey {
        BTreeMap({ (sought: MapKey, stored: MapKey) throws(Panic) in try Ordered.cmp(sought, stored) }, drops)
    }

    /// An empty map that compares and drops as this one does.
    func emptied() -> BTreeMap<MapKey, Payload> { BTreeMap(compare, drops) }

    /// Searches for `key`; a comparison that panics runs `unwound` as it unwinds.
    func searching(_ key: MapKey, _ unwound: () throws(Panic) -> Void) throws(Panic) -> TreeFound<MapKey, Payload>? {
        do {
            return try search(key)
        } catch let panic {
            Panics.unwinding(panic, unwound)
            throw panic
        }
    }

    /// The pairs right of `from` up to the edge `to`, in order.
    static func between(_ from: TreeHandle<MapKey, Payload>, _ to: TreeHandle<MapKey, Payload>?) -> [TreeHandle<MapKey, Payload>] {
        var found: [TreeHandle<MapKey, Payload>] = []
        var edge = from
        while to.map({ (end: TreeHandle<MapKey, Payload>) in !edge.same(end) }) ?? true {
            guard let kv = edge.nextKv() else { break }
            found.append(kv)
            edge = kv.nextLeafEdge()
        }
        return found
    }

    /// Every pair of the map, in order.
    var handles: [TreeHandle<MapKey, Payload>] {
        root.map { (tree: TreeNode<MapKey, Payload>) in BTreeMap.between(tree.firstLeafEdge(), nil) } ?? []
    }

    var pairs: [(MapKey, Payload)] {
        handles.map { (kv: TreeHandle<MapKey, Payload>) in (kv.key, kv.value) }
    }

    /// The place of the value of `kv`, a write through which a view makes its source's too.
    func place(_ kv: TreeHandle<MapKey, Payload>) -> MutRef<Payload> {
        guard placing != nil || viewers != nil else {
            return MutRef(get: { kv.node.values[kv.index] }, set: { (written: Payload) in kv.node.values[kv.index] = written })
        }
        return MutRef(
            get: { kv.node.values[kv.index] },
            set: { [self] (written: Payload) in
                kv.node.values[kv.index] = written
                wrote()
            })
    }

    /// The pair of `key`, or the leaf edge it would go at; nil for a map with no tree yet.
    func search(_ key: MapKey) throws(Panic) -> TreeFound<MapKey, Payload>? {
        guard let root else { return nil }
        return try root.searchTree(key, compare)
    }

    func found(_ key: MapKey) throws(Panic) -> TreeHandle<MapKey, Payload>? {
        guard case .kv(let kv) = try search(key) else { return nil }
        return kv
    }

    func foundBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> TreeHandle<MapKey, Payload>?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        guard let root else { return nil }
        let result = try root.searchTree(key) { (sought: Query, stored: MapKey) throws(Panic) in
            try Ordered.cmp(sought, try Borrowing.borrow(stored))
        }
        guard case .kv(let kv) = result else { return nil }
        return kv
    }

    /// Inserts a pair at the leaf edge `edge`, or into a new root where there is no tree.
    @discardableResult
    func insert(at edge: TreeHandle<MapKey, Payload>?, _ key: MapKey, _ value: Payload) -> TreeHandle<MapKey, Payload> {
        length += 1
        guard let edge, root != nil else {
            let leaf = TreeNode<MapKey, Payload>(height: 0)
            root = leaf
            return leaf.push(key, value)
        }
        return edge.insertRecursing(key, value) { (split: TreeSplit<MapKey, Payload>) in
            let grown = split.left.pushInternalLevel()
            grown.push(split.key, split.value, split.right)
            root = grown
        }
    }

    /// Removes the pair `kv`, and says where the leaf edge it leaves is.
    func remove(at kv: TreeHandle<MapKey, Payload>) -> TreeRemoved<MapKey, Payload> {
        var emptied = false
        let removed = kv.removeKvTracking { emptied = true }
        length -= 1
        if emptied, let tree = root { root = tree.popInternalLevel() }
        return removed
    }

    /// Inserts the pair, or replaces the value of an equal key, which keeps its key: the key given
    /// is dropped when the entry is made, before the value is set, and a panic of that drop drops
    /// the value as it unwinds. A comparison that panics drops the key given, then the value.
    public func insert(_ key: MapKey, _ value: Payload) throws(Panic) -> Payload? {
        defer { wrote() }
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

    public func get(_ key: MapKey) throws(Panic) -> Payload? { try found(key)?.value }

    public func getBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Payload?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try foundBorrowed(key, borrowing, ordered)?.value
    }

    public func getKeyValueBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> (MapKey, Payload)?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try foundBorrowed(key, borrowing, ordered).map { (kv: TreeHandle<MapKey, Payload>) in (kv.key, kv.value) }
    }

    public func getKeyValue(_ key: MapKey) throws(Panic) -> (MapKey, Payload)? {
        try found(key).map { (kv: TreeHandle<MapKey, Payload>) in (kv.key, kv.value) }
    }

    public func getMut(_ key: MapKey) throws(Panic) -> MutRef<Payload>? { try found(key).map(place) }

    public func getMutBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> MutRef<Payload>?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try foundBorrowed(key, borrowing, ordered).map(place)
    }

    public func containsKey(_ key: MapKey) throws(Panic) -> Swift.Bool { try found(key) != nil }

    public func containsKeyBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try foundBorrowed(key, borrowing, ordered) != nil
    }

    /// `Index` by a key the map's keys borrow as, which there must be.
    public func indexBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type, at location: Location
    ) throws(Panic) -> Payload
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        guard let kv = try foundBorrowed(key, borrowing, ordered) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return kv.value
    }

    public func index(_ key: MapKey, at location: Location) throws(Panic) -> Payload {
        guard let kv = try found(key) else {
            try Panics.raise("no entry found for key", at: location)
        }
        return kv.value
    }

    public func removeEntry(_ key: MapKey) throws(Panic) -> (MapKey, Payload)? {
        defer { wrote() }
        guard let kv = try found(key) else { return nil }
        let removed = remove(at: kv)
        return (removed.key, removed.value)
    }

    public func removeEntryBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> (MapKey, Payload)?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        defer { wrote() }
        guard let kv = try foundBorrowed(key, borrowing, ordered) else { return nil }
        let removed = remove(at: kv)
        return (removed.key, removed.value)
    }

    public func removeBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ key: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Payload?
    where Borrowing.Value == MapKey, Borrowing.Borrowed == Query, Ordered.Value == Query {
        guard let removed = try removeEntryBorrowed(key, borrowing, ordered) else { return nil }
        try drops.dropKey(removed.0)
        return removed.1
    }

    /// Removes the pair of `key`, dropping its key, and gives back its value. A key whose
    /// destructor panics loses the value with it, as Rust's closure that drops it loses its return.
    public func remove(_ key: MapKey) throws(Panic) -> Payload? {
        guard let removed = try removeEntry(key) else { return nil }
        try drops.dropKey(removed.0)
        return removed.1
    }

    public var len: Swift.UInt { Swift.UInt(length) }
    public var isEmpty: Swift.Bool { length == 0 }

    /// The pairs in the order dropping the map drops them.
    var dropOrder: [(MapKey, Payload)] { root?.pairsInDropOrder() ?? [] }

    /// Empties the map, dropping its pairs as dropping the map does.
    public func clear() throws(Panic) {
        defer { wrote() }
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

    public func keys() -> Listed<MapKey> { Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in kv.key }) }
    public func values() -> Listed<Payload> { Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in kv.value }) }
    public func valuesMut() -> Listed<MutRef<Payload>> { Listed(handles.map(place)) }
    public func iter() -> Listed<(MapKey, Payload)> { Listed(pairs) }

    public func iterMut() -> Listed<(MapKey, MutRef<Payload>)> {
        Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in (kv.key, place(kv)) })
    }

    /// The map turned into an iterator of its pairs, which leaves it empty and drops the pairs
    /// it still holds as it drops.
    public func intoIter() -> TreeIntoIter<(MapKey, Payload)> {
        defer { wrote() }
        let taken = TreeIntoIter(pairs)
        forget()
        guard drops.key != nil || drops.value != nil else { return taken }
        return taken.dropping { (pair: (MapKey, Payload)) throws(Panic) in try self.drops.dropPair(pair.0, pair.1) }
    }

    /// Removes the pairs `keep` says not to keep, front to back, as `extract_if` over the whole
    /// map does, and drops each as it goes. A panic of `keep` or of a destructor stops it there.
    func extracting(_ keep: (TreeHandle<MapKey, Payload>) throws(Panic) -> Swift.Bool) throws(Panic) {
        defer { wrote() }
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

    public func retain(_ keep: (MapKey, MutRef<Payload>) throws(Panic) -> Swift.Bool) throws(Panic) {
        try extracting { (kv: TreeHandle<MapKey, Payload>) throws(Panic) in try keep(kv.key, place(kv)) }
    }

    /// `retain` of values that are objects, which a `&mut` of is the object.
    public func retainObjects(_ keep: (MapKey, Payload) throws(Panic) -> Swift.Bool) throws(Panic) {
        try extracting { (kv: TreeHandle<MapKey, Payload>) throws(Panic) in try keep(kv.key, kv.value) }
    }

    /// Inserts each pair in turn by a `for_each`; one whose key is there replaces its value,
    /// which is dropped. The iterator is dropped once it is done, and as a panic unwinds.
    public func extend(_ items: Iter<(MapKey, Payload)>) throws(Panic) {
        try items.owning { () throws(Panic) in
            try items.forEach({ (pair: (MapKey, Payload)) throws(Panic) in
                if let previous = try insert(pair.0, pair.1) { try drops.dropValue(previous) }
            }, at: StdLocations.current.iterators.btreeMapExtendForEach)
        }
        try items.drop()
    }

    /// The pairs in the bounds. Ends that are both excluded and equal, by `PartialEq::eq`, panic,
    /// then a start past the end, as `PartialOrd::gt` of the bounds says; then the tree is
    /// searched for both ends at once, comparing nothing once they part.
    public func range<
        Query, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Query>, _ end: Bound<Query>, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> Listed<(MapKey, Payload)>
    where
        Ordered.Value == Query, Ordered.Other == Query, Comparing.Value == Query, Comparing.Other == Query,
        Searching.Value == Query, Borrowing.Value == MapKey, Borrowing.Borrowed == Query
    {
        try ranged(start, end, .map, ordered, comparing, searching, borrowing)
    }

    /// `range_mut`: the same pairs, each value lent mutably.
    public func rangeMut<
        Query, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Query>, _ end: Bound<Query>, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> Listed<(MapKey, MutRef<Payload>)>
    where
        Ordered.Value == Query, Ordered.Other == Query, Comparing.Value == Query, Comparing.Other == Query,
        Searching.Value == Query, Borrowing.Value == MapKey, Borrowing.Borrowed == Query
    {
        let handles = try rangedHandles(start, end, .map, ordered, comparing, searching, borrowing)
        return Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in (kv.key, place(kv)) }, counted: false)
    }

    /// `range` of the map, or of the set it holds the elements of, whose name a panic says, at
    /// the sites Rust's search panics at for each.
    func ranged<
        Query, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Query>, _ end: Bound<Query>, _ collection: RangedCollection, _ ordered: Ordered.Type,
        _ comparing: Comparing.Type, _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> Listed<(MapKey, Payload)>
    where
        Ordered.Value == Query, Ordered.Other == Query, Comparing.Value == Query, Comparing.Other == Query,
        Searching.Value == Query, Borrowing.Value == MapKey, Borrowing.Borrowed == Query
    {
        let handles = try rangedHandles(start, end, collection, ordered, comparing, searching, borrowing)
        return Listed(handles.map { (kv: TreeHandle<MapKey, Payload>) in (kv.key, kv.value) }, counted: false)
    }

    /// The pairs in the bounds, where they are in the tree.
    func rangedHandles<
        Query, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Query>, _ end: Bound<Query>, _ collection: RangedCollection, _ ordered: Ordered.Type,
        _ comparing: Comparing.Type, _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> [TreeHandle<MapKey, Payload>]
    where
        Ordered.Value == Query, Ordered.Other == Query, Comparing.Value == Query, Comparing.Other == Query,
        Searching.Value == Query, Borrowing.Value == MapKey, Borrowing.Borrowed == Query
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
        let compareBound = { (sought: Query, stored: MapKey) throws(Panic) in
            try Searching.cmp(sought, Borrowing.borrow(stored))
        }
        guard let edges = try tree.leafEdgesSpanning(
            BTreeMap.searchBound(start), BTreeMap.searchBound(end), compareBound)
        else { return [] }
        let (front, back) = edges
        return BTreeMap.between(front, back)
    }

    static func endKey<Query>(_ bound: Bound<Query>) -> Query? {
        switch bound {
        case .Included(let key), .Excluded(let key): key
        case .Unbounded: nil
        }
    }

    /// What the tree is searched for at one end of a range.
    static func searchBound<Query>(_ bound: Bound<Query>) -> SearchBound<Query> {
        switch bound {
        case .Included(let key): .included(key)
        case .Excluded(let key): .excluded(key)
        case .Unbounded: .allIncluded
        }
    }

    func firstKv() -> TreeHandle<MapKey, Payload>? {
        guard let tree = root else { return nil }
        let edge = tree.firstLeafEdge()
        return edge.index < edge.node.len ? edge : nil
    }

    func lastKv() -> TreeHandle<MapKey, Payload>? {
        root?.lastLeafEdge().nextBackKv()
    }

    public func firstKeyValue() -> (MapKey, Payload)? { firstKv().map { (kv: TreeHandle<MapKey, Payload>) in (kv.key, kv.value) } }
    public func lastKeyValue() -> (MapKey, Payload)? { lastKv().map { (kv: TreeHandle<MapKey, Payload>) in (kv.key, kv.value) } }

    public func popFirst() -> (MapKey, Payload)? {
        defer { wrote() }
        guard let kv = firstKv() else { return nil }
        let removed = remove(at: kv)
        return (removed.key, removed.value)
    }

    public func popLast() -> (MapKey, Payload)? {
        defer { wrote() }
        guard let kv = lastKv() else { return nil }
        let removed = remove(at: kv)
        return (removed.key, removed.value)
    }

    /// Moves the pairs from `key` on into a new map.
    public func splitOff(_ key: MapKey) throws(Panic) -> BTreeMap<MapKey, Payload> {
        defer { wrote() }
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
    public func replace(with other: BTreeMap<MapKey, Payload>) -> BTreeMap<MapKey, Payload> {
        defer { wrote() }
        let old = emptied()
        old.root = root
        old.length = length
        root = other.root
        length = other.length
        return old
    }

    /// `mem::swap` of two maps.
    public func swap(with other: BTreeMap<MapKey, Payload>) {
        if self === other { return }
        let held = replace(with: other)
        _ = other.replace(with: held)
    }
}

/// `BTreeSet`: a `BTreeMap` of its elements to nothing, as Rust's is, so it compares elements
/// exactly as the map compares keys.
public final class BTreeSet<Held> {
    let map: BTreeMap<Held, ()>

    init(_ map: BTreeMap<Held, ()>) {
        self.map = map
    }

    public static func new<Ordered: OrdWitness>(
        _ ordered: Ordered.Type, _ drops: EntryDrops<Held, ()> = .none
    ) -> BTreeSet<Held> where Ordered.Value == Held {
        BTreeSet(BTreeMap.new(ordered, drops))
    }

    /// `FromIterator` and `From<[T; N]>`: the values gathered into a vector, which drops the
    /// iterator, sorted stably by `PartialOrd::lt`, then of each run of equal ones the last,
    /// pushed into a tree as a map's entries are.
    public static func gathered<Ordered: OrdWitness, Comparing: PartialEqWitness>(
        _ items: Iter<Held>, _ ordered: Ordered.Type, _ comparing: Comparing.Type, _ layout: SortLayout,
        _ drops: EntryDrops<Held, ()> = .none
    ) throws(Panic) -> BTreeSet<Held> where Ordered.Value == Held, Comparing.Value == Held, Comparing.Other == Held {
        let values = try items.collectVec(.unknown).elements
        let kept = try sortedDistinct(
            values,
            { (left: Held, right: Held) throws(Panic) in
                try Ordered.Comparing.lt(
                    left, right, at: StdLocations.current.collections.btreeSetFromIterLt)
            },
            { (left: Held, right: Held) throws(Panic) in try Comparing.ne(left, right) }, layout,
            { (value: Held) throws(Panic) in try drops.dropKey(value) })
        let set = new(ordered, drops)
        if kept.isEmpty { return set }
        let (root, length) = TreeNode<Held, ()>(height: 0).bulkPush(kept.map { (value: Held) in (value, ()) })
        set.map.root = root
        set.map.length = length
        return set
    }

    /// Whether the value was not there; one equal to an element leaves the element.
    public func insert(_ value: Held) throws(Panic) -> Swift.Bool { try map.insert(value, ()) == nil }
    public func get(_ value: Held) throws(Panic) -> Held? { try map.getKeyValue(value).map { (pair: (Held, ())) in pair.0 } }
    public func getBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ value: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Held?
    where Borrowing.Value == Held, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try map.getKeyValueBorrowed(value, borrowing, ordered).map { (pair: (Held, ())) in pair.0 }
    }

    /// The stored element equal to `value`, or one made from `value` and inserted at its edge. One
    /// made that is not equal to `value` panics, and is dropped, as one whose comparison panics is.
    public func getOrInsertWith<Equal: PartialEqWitness>(
        _ value: Held, _ make: (Held) throws(Panic) -> Held, _ equal: Equal.Type
    ) throws(Panic) -> Held where Equal.Value == Held, Equal.Other == Held {
        let found = try map.search(value)
        let edge: TreeHandle<Held, ()>?
        switch found {
        case .kv(let stored): return stored.key
        case .edge(let foundEdge): edge = foundEdge
        case nil: edge = nil
        }
        let made = try make(value)
        do {
            let location = StdLocations.current.collections.btreeSetGetOrInsertWithEq
            if try !Equal.eq(made, value, at: location) {
                try Panics.raise(Str("new value is not equal"), at: .libraryCall)
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try map.drops.dropKey(made) }
            throw panic
        }
        map.insert(at: edge, made, ())
        return made
    }

    /// Removes the element equal to `value`, and drops it.
    public func remove(_ value: Held) throws(Panic) -> Swift.Bool { try map.remove(value) != nil }
    public func removeBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ value: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == Held, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try map.removeBorrowed(value, borrowing, ordered) != nil
    }
    public func take(_ value: Held) throws(Panic) -> Held? { try map.removeEntry(value).map { (pair: (Held, ())) in pair.0 } }
    public func contains(_ value: Held) throws(Panic) -> Swift.Bool { try map.containsKey(value) }
    public func containsBorrowed<Query, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ value: Query, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == Held, Borrowing.Borrowed == Query, Ordered.Value == Query {
        try map.containsKeyBorrowed(value, borrowing, ordered)
    }
    public var len: Swift.UInt { map.len }
    public var isEmpty: Swift.Bool { map.isEmpty }
    public func clear() throws(Panic) { try map.clear() }
    public func iter() -> Listed<Held> { map.keys() }

    /// The set turned into an iterator of its elements, which leaves it empty and drops the
    /// elements it still holds as it drops.
    public func intoIter() -> TreeIntoIter<Held> {
        let values = TreeIntoIter(map.pairs.map { (pair: (Held, ())) in pair.0 })
        map.forget()
        guard let dropKey = map.drops.key else { return values }
        return values.dropping(dropKey)
    }

    /// The set's drop, which drops its elements as `clear` does.
    public func drop() throws(Panic) { try map.drop() }

    public func retain(_ keep: (Held) throws(Panic) -> Swift.Bool) throws(Panic) {
        try map.retainObjects { (value: Held, _: ()) throws(Panic) in try keep(value) }
    }

    /// The elements in the bounds, checked as the map checks them, and named the set's.
    public func range<
        Query, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Query>, _ end: Bound<Query>, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> Listed<Held>
    where
        Ordered.Value == Query, Ordered.Other == Query, Comparing.Value == Query, Comparing.Other == Query,
        Searching.Value == Query, Borrowing.Value == Held, Borrowing.Borrowed == Query
    {
        let pairs = try map.ranged(start, end, .set, ordered, comparing, searching, borrowing)
        var values: [Held] = []
        while let pair = try pairs.next() { values.append(pair.0) }
        return Listed(values, counted: false)
    }

    /// Inserts each value in turn by a `for_each`; one equal to an element is dropped. The
    /// iterator is dropped once it is done, and as a panic unwinds.
    public func extend(_ values: Iter<Held>) throws(Panic) {
        try values.owning { () throws(Panic) in
            try values.forEach({ (value: Held) throws(Panic) in _ = try insert(value) },
                at: StdLocations.current.iterators.btreeSetExtendForEach)
        }
        try values.drop()
    }

    public func first() -> Held? { map.firstKeyValue()?.0 }
    public func last() -> Held? { map.lastKeyValue()?.0 }
    public func popFirst() -> Held? { map.popFirst()?.0 }
    public func popLast() -> Held? { map.popLast()?.0 }
    public func splitOff(_ value: Held) throws(Panic) -> BTreeSet<Held> { BTreeSet(try map.splitOff(value)) }
    public func append(_ other: BTreeSet<Held>) throws(Panic) { try map.append(other.map) }

    /// `mem::replace` of the set a `&mut` is, and an assignment through one.
    public func replace(with other: BTreeSet<Held>) -> BTreeSet<Held> { BTreeSet(map.replace(with: other.map)) }

    /// `mem::swap` of two sets.
    public func swap(with other: BTreeSet<Held>) { map.swap(with: other.map) }
}

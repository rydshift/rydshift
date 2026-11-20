/// `BTreeSet`: a `BTreeMap` of its elements to nothing, as Rust's is, so it compares elements
/// exactly as the map compares keys.
public final class BTreeSet<T> {
    let map: BTreeMap<T, ()>

    init(_ map: BTreeMap<T, ()>) {
        self.map = map
    }

    public static func new<Ordered: OrdWitness>(
        _ ordered: Ordered.Type, _ drops: EntryDrops<T, ()> = .none
    ) -> BTreeSet<T> where Ordered.Value == T {
        BTreeSet(BTreeMap.new(ordered, drops))
    }

    /// `FromIterator` and `From<[T; N]>`: the values gathered into a vector, which drops the
    /// iterator, sorted stably by `PartialOrd::lt`, then of each run of equal ones the last,
    /// pushed into a tree as a map's entries are.
    public static func gathered<Ordered: OrdWitness, Comparing: PartialEqWitness>(
        _ items: Iter<T>, _ ordered: Ordered.Type, _ comparing: Comparing.Type, _ layout: SortLayout,
        _ drops: EntryDrops<T, ()> = .none
    ) throws(Panic) -> BTreeSet<T> where Ordered.Value == T, Comparing.Value == T, Comparing.Other == T {
        let values = try items.collectVec(.unknown).elements
        let kept = try sortedDistinct(
            values,
            { (left: T, right: T) throws(Panic) in
                try Ordered.Comparing.lt(
                    left, right, at: StdLocations.current.collections.btreeSetFromIterLt)
            },
            { (left: T, right: T) throws(Panic) in try Comparing.ne(left, right) }, layout,
            { (value: T) throws(Panic) in try drops.dropKey(value) })
        let set = new(ordered, drops)
        if kept.isEmpty { return set }
        let (root, length) = TreeNode<T, ()>(height: 0).bulkPush(kept.map { (value: T) in (value, ()) })
        set.map.root = root
        set.map.length = length
        return set
    }

    /// Whether the value was not there; one equal to an element leaves the element.
    public func insert(_ value: T) throws(Panic) -> Swift.Bool { try map.insert(value, ()) == nil }
    public func get(_ value: T) throws(Panic) -> T? { try map.getKeyValue(value).map { (pair: (T, ())) in pair.0 } }
    public func getBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ value: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> T?
    where Borrowing.Value == T, Borrowing.Borrowed == Q, Ordered.Value == Q {
        try map.getKeyValueBorrowed(value, borrowing, ordered).map { (pair: (T, ())) in pair.0 }
    }

    /// The stored element equal to `value`, or one made from `value` and inserted at its edge. One
    /// made that is not equal to `value` panics, and is dropped, as one whose comparison panics is.
    public func getOrInsertWith<Equal: PartialEqWitness>(
        _ value: T, _ make: (T) throws(Panic) -> T, _ equal: Equal.Type
    ) throws(Panic) -> T where Equal.Value == T, Equal.Other == T {
        let found = try map.search(value)
        let edge: TreeHandle<T, ()>?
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
    public func remove(_ value: T) throws(Panic) -> Swift.Bool { try map.remove(value) != nil }
    public func removeBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ value: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == T, Borrowing.Borrowed == Q, Ordered.Value == Q {
        try map.removeBorrowed(value, borrowing, ordered) != nil
    }
    public func take(_ value: T) throws(Panic) -> T? { try map.removeEntry(value).map { (pair: (T, ())) in pair.0 } }
    public func contains(_ value: T) throws(Panic) -> Swift.Bool { try map.containsKey(value) }
    public func containsBorrowed<Q, Borrowing: BorrowWitness, Ordered: OrdWitness>(
        _ value: Q, _ borrowing: Borrowing.Type, _ ordered: Ordered.Type
    ) throws(Panic) -> Swift.Bool
    where Borrowing.Value == T, Borrowing.Borrowed == Q, Ordered.Value == Q {
        try map.containsKeyBorrowed(value, borrowing, ordered)
    }
    public var len: Swift.UInt { map.len }
    public var isEmpty: Swift.Bool { map.isEmpty }
    public func clear() throws(Panic) { try map.clear() }
    public func iter() -> Listed<T> { map.keys() }

    /// The set turned into an iterator of its elements, which leaves it empty and drops the
    /// elements it still holds as it drops.
    public func intoIter() -> TreeIntoIter<T> {
        let values = TreeIntoIter(map.pairs.map { (pair: (T, ())) in pair.0 })
        map.forget()
        guard let dropKey = map.drops.key else { return values }
        return values.dropping(dropKey)
    }

    /// The set's drop, which drops its elements as `clear` does.
    public func drop() throws(Panic) { try map.drop() }

    public func retain(_ keep: (T) throws(Panic) -> Swift.Bool) throws(Panic) {
        try map.retainObjects { (value: T, _: ()) throws(Panic) in try keep(value) }
    }

    /// The elements in the bounds, checked as the map checks them, and named the set's.
    public func range<
        Q, Ordered: PartialOrdWitness, Comparing: PartialEqWitness,
        Searching: OrdWitness, Borrowing: BorrowWitness
    >(
        _ start: Bound<Q>, _ end: Bound<Q>, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ searching: Searching.Type, _ borrowing: Borrowing.Type
    ) throws(Panic) -> Listed<T>
    where
        Ordered.Value == Q, Ordered.Other == Q, Comparing.Value == Q, Comparing.Other == Q,
        Searching.Value == Q, Borrowing.Value == T, Borrowing.Borrowed == Q
    {
        let pairs = try map.ranged(start, end, .set, ordered, comparing, searching, borrowing)
        var values: [T] = []
        while let pair = try pairs.next() { values.append(pair.0) }
        return Listed(values, counted: false)
    }

    /// Inserts each value in turn by a `for_each`; one equal to an element is dropped. The
    /// iterator is dropped once it is done, and as a panic unwinds.
    public func extend(_ values: Iter<T>) throws(Panic) {
        try values.owning { () throws(Panic) in
            try values.forEach({ (value: T) throws(Panic) in _ = try insert(value) },
                at: StdLocations.current.iterators.btreeSetExtendForEach)
        }
        try values.drop()
    }

    public func first() -> T? { map.firstKeyValue()?.0 }
    public func last() -> T? { map.lastKeyValue()?.0 }
    public func popFirst() -> T? { map.popFirst()?.0 }
    public func popLast() -> T? { map.popLast()?.0 }
    public func splitOff(_ value: T) throws(Panic) -> BTreeSet<T> { BTreeSet(try map.splitOff(value)) }
    public func append(_ other: BTreeSet<T>) throws(Panic) { try map.append(other.map) }

    /// `mem::replace` of the set a `&mut` is, and an assignment through one.
    public func replace(with other: BTreeSet<T>) -> BTreeSet<T> { BTreeSet(map.replace(with: other.map)) }

    /// `mem::swap` of two sets.
    public func swap(with other: BTreeSet<T>) { map.swap(with: other.map) }
}

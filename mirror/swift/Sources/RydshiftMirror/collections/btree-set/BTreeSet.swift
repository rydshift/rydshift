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
        let values = try items.collectVec().elements
        let kept = try sortedDistinct(
            values, { (left: T, right: T) throws(Panic) in try Ordered.Comparing.lt(left, right) },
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
    /// Removes the element equal to `value`, and drops it.
    public func remove(_ value: T) throws(Panic) -> Swift.Bool { try map.remove(value) != nil }
    public func take(_ value: T) throws(Panic) -> T? { try map.removeEntry(value).map { (pair: (T, ())) in pair.0 } }
    public func contains(_ value: T) throws(Panic) -> Swift.Bool { try map.containsKey(value) }
    public var len: Swift.UInt { map.len }
    public var isEmpty: Swift.Bool { map.isEmpty }
    public func clear() throws(Panic) { try map.clear() }
    public func iter() -> Listed<T> { map.keys() }

    public func intoIter() -> Listed<T> {
        let values = map.keys()
        map.forget()
        return values
    }

    public func retain(_ keep: (T) throws(Panic) -> Swift.Bool) throws(Panic) {
        try map.retainObjects { (value: T, _: ()) throws(Panic) in try keep(value) }
    }

    /// The elements in the bounds, checked as the map checks them, and named the set's.
    public func range<Ordered: PartialOrdWitness, Comparing: PartialEqWitness>(
        _ start: Bound<T>, _ end: Bound<T>, _ ordered: Ordered.Type, _ comparing: Comparing.Type
    ) throws(Panic) -> Listed<T>
    where Ordered.Value == T, Ordered.Other == T, Comparing.Value == T, Comparing.Other == T {
        let pairs = try map.ranged(start, end, "BTreeSet", ordered, comparing)
        var values: [T] = []
        while let pair = try pairs.next() { values.append(pair.0) }
        return Listed(values, counted: false)
    }

    public func extend(_ values: Iter<T>) throws(Panic) {
        while let value = try values.next() { _ = try insert(value) }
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

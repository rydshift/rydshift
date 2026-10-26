// The methods of `Iterator` that consume what it gives, each as Rust's default does.

extension Iter {
    public func count() throws(Panic) -> Swift.UInt {
        var total: Swift.UInt = 0
        while try next() != nil { total += 1 }
        return total
    }

    public func last() throws(Panic) -> Item? {
        var last: Item? = nil
        while let value = try next() { last = value }
        return last
    }

    public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        while let value = try next() { accumulated = try folder(accumulated, value) }
        return accumulated
    }

    public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        while let value = try nextBack() { accumulated = try folder(accumulated, value) }
        return accumulated
    }

    public func reduce(_ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item? {
        guard let first = try next() else { return nil }
        return try fold(first, reducer)
    }

    public func forEach(_ visitor: (Item) throws(Panic) -> Void) throws(Panic) {
        while let value = try next() { try visitor(value) }
    }

    public func all(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        while let value = try next() {
            if !(try predicate(value)) { return false }
        }
        return true
    }

    public func any(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        while let value = try next() {
            if try predicate(value) { return true }
        }
        return false
    }

    public func find(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        while let value = try next() {
            if try predicate(value) { return value }
        }
        return nil
    }

    public func rfind(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        while let value = try nextBack() {
            if try predicate(value) { return value }
        }
        return nil
    }

    public func findMap<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped? {
        while let value = try next() {
            if let mapped = try mapper(value) { return mapped }
        }
        return nil
    }

    public func position(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        var index: Swift.UInt = 0
        while let value = try next() {
            if try predicate(value) { return index }
            index += 1
        }
        return nil
    }

    /// As Rust's: counted down from the length, from the back.
    public func rposition(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        var index = try len()
        while let value = try nextBack() {
            index -= 1
            if try predicate(value) { return index }
        }
        return nil
    }

    /// `max_by`: of equal items, the last.
    public func maxBy(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        try reduce { (best: Item, value: Item) throws(Panic) in
            try compare(best, value) == .Greater ? best : value
        }
    }

    /// `min_by`: of equal items, the first.
    public func minBy(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        try reduce { (best: Item, value: Item) throws(Panic) in
            try compare(best, value) == .Greater ? value : best
        }
    }

    public func max<Compared: OrdWitness>(_ compared: Compared.Type) throws(Panic) -> Item?
    where Compared.Value == Item {
        try maxBy { (best: Item, value: Item) throws(Panic) in try Compared.cmp(best, value) }
    }

    public func min<Compared: OrdWitness>(_ compared: Compared.Type) throws(Panic) -> Item?
    where Compared.Value == Item {
        try minBy { (best: Item, value: Item) throws(Panic) in try Compared.cmp(best, value) }
    }

    /// `max_by_key`: each item's key is made once, as it is reached.
    public func maxByKey<Compared: OrdWitness>(
        _ key: @escaping (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type
    ) throws(Panic) -> Item? {
        let keyed = map { (value: Item) throws(Panic) in (try key(value), value) }
        return try keyed.maxBy { (best: (Compared.Value, Item), value: (Compared.Value, Item)) throws(Panic) in
            try Compared.cmp(best.0, value.0)
        }?.1
    }

    public func minByKey<Compared: OrdWitness>(
        _ key: @escaping (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type
    ) throws(Panic) -> Item? {
        let keyed = map { (value: Item) throws(Panic) in (try key(value), value) }
        return try keyed.minBy { (best: (Compared.Value, Item), value: (Compared.Value, Item)) throws(Panic) in
            try Compared.cmp(best.0, value.0)
        }?.1
    }

    /// `partition` into two vectors: those `predicate` holds of, then the rest.
    public func partition(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> (Vec<Item>, Vec<Item>)
    {
        let accepted = Vec<Item>()
        let rejected = Vec<Item>()
        while let value = try next() {
            if try predicate(value) { accepted.push(value) } else { rejected.push(value) }
        }
        return (accepted, rejected)
    }

    /// `unzip` into two vectors.
    public func unzip<Left, Right>() throws(Panic) -> (Vec<Left>, Vec<Right>) where Item == (Left, Right) {
        let left = Vec<Left>()
        let right = Vec<Right>()
        while let (first, second) = try next() {
            left.push(first)
            right.push(second)
        }
        return (left, right)
    }

    /// `try_fold` whose closure gives an `Option`: it stops at the first `None`.
    public func tryFoldOption<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated?
    ) throws(Panic) -> Accumulated? {
        var accumulated = initial
        while let value = try next() {
            guard let folded = try folder(accumulated, value) else { return nil }
            accumulated = folded
        }
        return accumulated
    }

    /// `try_fold` whose closure gives a `Result`: it stops at the first `Err`.
    public func tryFoldResult<Accumulated, Failure>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> RustResult<Accumulated, Failure>
    ) throws(Panic) -> RustResult<Accumulated, Failure> {
        var accumulated = initial
        while let value = try next() {
            switch try folder(accumulated, value) {
            case .ok(let folded): accumulated = folded
            case .err(let failure): return .err(failure)
            }
        }
        return .ok(accumulated)
    }

    public func tryForEachOption(_ visitor: (Item) throws(Panic) -> Void?) throws(Panic) -> Void? {
        try tryFoldOption(()) { (_: Void, value: Item) throws(Panic) in try visitor(value) }
    }

    public func tryForEachResult<Failure>(_ visitor: (Item) throws(Panic) -> RustResult<Void, Failure>)
        throws(Panic) -> RustResult<Void, Failure>
    {
        try tryFoldResult(()) { (_: Void, value: Item) throws(Panic) in try visitor(value) }
    }

    /// `is_sorted_by`: whether `ordered` holds of each item and the one after it.
    public func isSortedBy(_ ordered: (Item, Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard var last = try next() else { return true }
        while let current = try next() {
            if !(try ordered(last, current)) { return false }
            last = current
        }
        return true
    }

    /// `is_sorted`: each item `<=` the one after it.
    public func isSorted<Compared: PartialOrdWitness>(_ compared: Compared.Type) throws(Panic) -> Swift.Bool
    where Compared.Value == Item, Compared.Other == Item {
        try isSortedBy { (last: Item, current: Item) throws(Panic) in try Compared.le(last, current) }
    }

    public func isSortedByKey<Compared: PartialOrdWitness>(
        _ key: @escaping (Item) throws(Panic) -> Compared.Value, _ compared: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Other == Compared.Value {
        try map(key).isSorted(compared)
    }
}

extension Iter {
    /// `eq`: whether the two give equal items, as many of each.
    public func eq<Compared: PartialEqWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Swift.Bool where Compared.Value == Item
    {
        while true {
            guard let value = try next() else { return try other.next() == nil }
            guard let paired = try other.next() else { return false }
            if !(try Compared.eq(value, paired)) { return false }
        }
    }

    public func ne<Compared: PartialEqWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Swift.Bool where Compared.Value == Item
    {
        !(try eq(other, compared))
    }

    /// `cmp`: the first ordering of two items that is not `Equal`, and otherwise which ran out
    /// first.
    public func cmp<Compared: OrdWitness>(_ other: Iter<Item>, _ compared: Compared.Type)
        throws(Panic) -> Ordering where Compared.Value == Item
    {
        while true {
            guard let value = try next() else { return try other.next() == nil ? .Equal : .Less }
            guard let paired = try other.next() else { return .Greater }
            let ordering = try Compared.cmp(value, paired)
            if ordering != .Equal { return ordering }
        }
    }

    public func partialCmp<Compared: PartialOrdWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Ordering? where Compared.Value == Item
    {
        while true {
            guard let value = try next() else { return try other.next() == nil ? .Equal : .Less }
            guard let paired = try other.next() else { return .Greater }
            let ordering = try Compared.partialCmp(value, paired)
            if ordering != .Equal { return ordering }
        }
    }

    public func lt<Compared: PartialOrdWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Swift.Bool where Compared.Value == Item
    {
        try partialCmp(other, compared) == .Less
    }

    public func le<Compared: PartialOrdWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Swift.Bool where Compared.Value == Item
    {
        let ordering = try partialCmp(other, compared)
        return ordering == .Less || ordering == .Equal
    }

    public func gt<Compared: PartialOrdWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Swift.Bool where Compared.Value == Item
    {
        try partialCmp(other, compared) == .Greater
    }

    public func ge<Compared: PartialOrdWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Swift.Bool where Compared.Value == Item
    {
        let ordering = try partialCmp(other, compared)
        return ordering == .Greater || ordering == .Equal
    }
}

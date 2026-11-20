// `Iterator::eq`, `cmp`, `partial_cmp` and their kin, as Rust's `iter_compare` steps the two:
// a `try_for_each` of the first, which takes the second's next item for each of its own.

extension Iter {
    /// The two compared item by item by `compare`, which stops at the first pair it decides by:
    /// what it stopped with, or, where neither did, how their lengths order.
    /// Each pair is the parameters of Rust's closure, dropped once it decides, the other's item
    /// first; an item the other has none to pair with is dropped, and so is one the other has
    /// left once this one ends.
    func compared<Other, Decided>(
        _ other: Iter<Other>, _ compare: (Item, Other) throws(Panic) -> Decided?
    ) throws(Panic) -> Flow<Ordering, Decided> {
        let flow = try tryFold(()) { (_: Void, item: Item) throws(Panic) -> Flow<Void, Flow<Ordering, Decided>> in
            guard let paired = try guarding(item, { () throws(Panic) in try other.next(at: StdLocations.current.iterators.iteratorCompareOtherNext) }) else {
                try discard(item)
                return .stop(.proceed(.Greater))
            }
            let decided = try Panics.withCleanup({ () throws(Panic) in try compare(item, paired) }) {
                () throws(Panic) in
                try Panics.withCleanup({ () throws(Panic) in try other.discard(paired) }) { () throws(Panic) in
                    try discard(item)
                }
            }
            guard let decided else { return .proceed(()) }
            return .stop(.stop(decided))
        }
        switch flow {
        case .proceed:
            guard let left = try other.next(at: StdLocations.current.iterators.iteratorCompareRestNext) else { return .proceed(.Equal) }
            try other.discard(left)
            return .proceed(.Less)
        case .stop(let stopped): return stopped
        }
    }

    /// `eq`: whether the two give equal items, as many of each. Of two that are `TrustedLen`,
    /// Rust's compares none where their hints say their lengths differ.
    public func eq<Compared: PartialEqWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Swift.Bool where Compared.Value == Item
    {
        if trustedLen && other.trustedLen {
            switch (try sizeHint().1, try other.sizeHint().1) {
            case (let own?, let theirs?) where own == theirs: break
            case (nil, nil): break
            case (_?, _?), (_?, nil), (nil, _?): return false
            }
        }
        let flow = try self.compared(other) { (item: Item, paired: Compared.Other) throws(Panic) -> Void? in
            try Compared.eq(
                item, paired, at: StdLocations.current.iterators.iteratorEqItem) ? nil : ()
        }
        guard case .proceed(.Equal) = flow else { return false }
        return true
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
        let flow = try self.compared(other) { (item: Item, paired: Item) throws(Panic) -> Ordering? in
            let ordering = try Compared.cmp(item, paired)
            return ordering == .Equal ? nil : ordering
        }
        switch flow {
        case .proceed(let ordering), .stop(let ordering): return ordering
        }
    }

    public func partialCmp<Compared: PartialOrdWitness>(_ other: Iter<Compared.Other>, _ compared: Compared.Type)
        throws(Panic) -> Ordering? where Compared.Value == Item
    {
        let flow = try self.compared(other) { (item: Item, paired: Compared.Other) throws(Panic) -> Ordering?? in
            let ordering = try Compared.partialCmp(
                item, paired, at: StdLocations.current.iterators.iteratorPartialCmpItem)
            return ordering == .Equal ? nil : .some(ordering)
        }
        switch flow {
        case .proceed(let ordering): return ordering
        case .stop(let ordering): return ordering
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

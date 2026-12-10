/// `Vec`'s `Extend`, which a deque's and a heap's are too: a `TrustedLen` iterator by a
/// `for_each`, once its hint says how many, and any other by `next`. The iterator is dropped
/// once it is done, and as a panic unwinds, which leaves what was pushed.
func extending<Item>(_ items: Iter<Item>, _ push: (Item) -> Void) throws(Panic) {
    try items.owning { () throws(Panic) in
        if items.trustedLen {
            guard try items.sizeHint().1 != nil else {
                try Panics.raise("capacity overflow", at: StdLocations.current.collections.capacityOverflow)
            }
            try items.forEach(push)
        } else {
            while let item = try items.next() { push(item) }
        }
    }
    try items.drop()
}

extension Vec {
    /// `Extend::extend`: a `TrustedLen` iterator reserved for at once by its upper bound, and any
    /// other as `extend_desugared` takes it, reserving one more than its hint says is left
    /// wherever the vector is full. The iterator is dropped once it is done, and as a panic
    /// unwinds, which leaves what was pushed.
    public func extend(_ items: Iter<Held>) throws(Panic) {
        try items.owning { () throws(Panic) in
            if items.trustedLen {
                guard let upper = try items.sizeHint().1 else { try Vec.capacityOverflow() }
                try reserve(upper)
                try items.forEach { (item: Held) in elements.append(item) }
                return
            }
            try extendDesugared(items)
        }
        try items.drop()
    }

    /// `extend_desugared`: each item pushed, one more than the iterator's hint says is left
    /// reserved first wherever the vector is full.
    func extendDesugared(_ items: Iter<Held>) throws(Panic) {
        while let item = try items.next(at: StdLocations.current.iterators.vecExtendNext) {
            if isFull {
                try items.guarding(item) { () throws(Panic) in
                    let (lower, _) = try items.sizeHint(at: StdLocations.current.iterators.vecExtendSizeHint)
                    let (more, overflow) = lower.addingReportingOverflow(1)
                    try reserve(overflow ? Swift.UInt.max : more)
                }
            }
            elements.append(item)
        }
    }

    /// Whether every place the vector has room for is taken, as `extend_desugared` reads it.
    var isFull: Swift.Bool {
        guard let element = growth.element, let held = cap else { return false }
        return len == (element.isZeroSized ? Swift.UInt.max : held)
    }

    /// `extend_from_slice`: a clone of each of `other`'s elements pushed in order. A clone that
    /// panics leaves those pushed before it.
    public func extendFromSlice<Cloned: CloneWitness, Others: Collection>(
        _ other: Others, _ witness: Cloned.Type
    ) throws(Panic) where Cloned.Value == Held, Others.Element == Held {
        try reserve(Swift.UInt(other.count))
        for element in other {
            elements.append(try Cloned.clone(
                element, at: StdLocations.current.collections.clonedIteratorElement))
        }
    }
}

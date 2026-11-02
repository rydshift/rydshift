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
    /// `Extend::extend`.
    public func extend(_ items: Iter<T>) throws(Panic) {
        try extending(items) { (item: T) in elements.append(item) }
    }

    /// `extend_from_slice`: a clone of each of `other`'s elements pushed in order. A clone that
    /// panics leaves those pushed before it.
    public func extendFromSlice<Cloned: CloneWitness, Others: Collection>(
        _ other: Others, _ witness: Cloned.Type
    ) throws(Panic) where Cloned.Value == T, Others.Element == T {
        elements.reserveCapacity(elements.count + other.count)
        for element in other {
            elements.append(try Cloned.clone(
                element, at: StdLocations.current.collections.clonedIteratorElement))
        }
    }
}

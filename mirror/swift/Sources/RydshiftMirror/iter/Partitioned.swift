// The unstable consumers of whether and how an iterator's items are partitioned, and
// `ExactSizeIterator::is_empty`, each as Rust's default writes it over the methods an impl may
// write its own of.

extension Iter {
    /// `is_partitioned`: every item the predicate holds of before every one it does not.
    public func isPartitioned(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        if try all(predicate, at: StdLocations.current.iterators.iteratorIsPartitionedAll) { return true }
        return !(try any(predicate, at: StdLocations.current.iterators.iteratorIsPartitionedAny))
    }

    /// `partition_in_place`: each first item the predicate does not hold of swapped with the last
    /// one it does, and how many it holds of. The predicate is lent what each item points at.
    public func partitionInPlace<Pointee>(_ predicate: (Pointee) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.UInt where Item == MutRef<Pointee>
    {
        var held: Swift.UInt = 0
        while true {
            let head = try find({ (item: Item) throws(Panic) -> Swift.Bool in
                let holds = try predicate(item.value)
                if holds { held &+= 1 }
                return !holds
            }, at: StdLocations.current.iterators.iteratorPartitionInPlaceFind)
            guard let head else { return held }
            let tail = try rfind({ (item: Item) throws(Panic) -> Swift.Bool in try predicate(item.value) },
                at: StdLocations.current.iterators.iteratorPartitionInPlaceRfind)
            guard let tail else { return held }
            let swapped = head.value
            head.value = tail.value
            tail.value = swapped
            held &+= 1
        }
    }

    /// `ExactSizeIterator::is_empty`: whether its length is nought.
    public func isEmpty() throws(Panic) -> Swift.Bool {
        try len(at: StdLocations.current.iterators.iteratorIsEmptyLen) == 0
    }
}

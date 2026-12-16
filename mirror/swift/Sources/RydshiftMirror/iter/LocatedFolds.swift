// The folds of a folder that tracks its caller, which the standard library hands the line of
// each of its calls.

extension Iter {
    public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: @escaping (Accumulated, Item, Location, Location) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if let exchange { return try exchange.fold(initial, folder) }
        return try locatedFoldImpl(initial, folder)
    }

    public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: @escaping (Accumulated, Item, Location, Location) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        if let exchange { return try exchange.rfold(initial, folder) }
        return try locatedRfoldImpl(initial, folder)
    }

    /// As Rust's: its first item, then a fold of the rest.
    public func reduce(_ reducer: @escaping (Item, Item, Location, Location) throws(Panic) -> Item) throws(Panic) -> Item? {
        guard let first = try next(at: StdLocations.current.iterators.iteratorReduceNext) else { return nil }
        return try fold(first, reducer)
    }
}

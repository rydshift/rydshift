// A hash map's `Extend`, as `hashbrown`'s: room reserved for the hint, all of it into an empty map
// and half into one that holds entries, then a `for_each` that inserts each pair.

extension HashMap {
    /// Reserves for what `items` holds, as `extend` does: all of its hint into an empty map, half
    /// otherwise; then inserts each by a `for_each`, dropping the value an equal key held. The
    /// iterator is dropped once it is done, and as a panic unwinds.
    public func extend(_ items: Iter<(MapKey, Payload)>, _ drops: EntryDrops<MapKey, Payload> = .none) throws(Panic) {
        try items.owning { () throws(Panic) in
            let (hint, _) = try items.sizeHint(
                at: isEmpty ? StdLocations.current.iterators.hashMapExtendSizeHint : StdLocations.current.iterators.hashMapExtendHalfSizeHint)
            try reserve(isEmpty ? hint : hint / 2 + hint % 2, drops)
            try items.forEach({ (entry: (MapKey, Payload)) throws(Panic) in
                if let replaced = try insert(entry.0, entry.1, drops) { try drops.dropValue(replaced) }
            }, at: StdLocations.current.iterators.hashMapExtendForEach)
        }
        try items.drop()
    }

    /// `extend_reserve`, as `hashbrown`'s: all of what is asked for into an empty map, half of
    /// it, rounded up, into one that holds entries.
    public func extendReserve(_ additional: Swift.UInt, _ drops: EntryDrops<MapKey, Payload> = .none) throws(Panic) {
        try reserve(isEmpty ? additional : additional / 2 + additional % 2, drops)
    }
}

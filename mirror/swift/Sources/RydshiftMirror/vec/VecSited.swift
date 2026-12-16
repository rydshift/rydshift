// The vector's functions that call a closure that tracks its caller from more than one of
// their lines, each call handed its line.

extension Vec {
    public func dedupBy(
        _ sameBucket: (MutRef<Held>, MutRef<Held>, Location, Location) throws(Panic) -> Swift.Bool,
        _ dropping: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        try dedupBy(
            first: { (current: MutRef<Held>, previous: MutRef<Held>) throws(Panic) in
                try sameBucket(current, previous, StdLocations.current.iterators.dedupByFirstCalled, StdLocations.current.library.fnMutCallMut)
            },
            rest: { (current: MutRef<Held>, previous: MutRef<Held>) throws(Panic) in
                try sameBucket(current, previous, StdLocations.current.iterators.dedupByRestCalled, StdLocations.current.library.fnMutCallMut)
            },
            dropping)
    }
}

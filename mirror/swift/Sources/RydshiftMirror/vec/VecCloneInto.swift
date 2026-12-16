// `<[T]>::clone_into`, which a vector's `clone_from` and a slice's `ToOwned` share.

extension Vec {
    /// The vector cut to the source's length, what is left cloned from the source's first
    /// elements in place, and clones of the rest pushed. `dropping` is the elements' glue, where
    /// they have any: the cut elements are dropped in order, the rest still dropped as one panics.
    public func clonedInto<Cloning: CloneWitness>(
        _ source: ArraySlice<Held>, _ cloning: Cloning.Type,
        _ dropping: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Cloning.Value == Held {
        if let dropping {
            try truncate(Swift.UInt(source.count), dropping)
        } else {
            truncate(Swift.UInt(source.count))
        }
        let kept = elements.count
        for index in 0..<kept {
            try Cloning.cloneFrom(
                &elements[index], source[source.startIndex + index],
                at: StdLocations.current.slices.sliceCloneIntoElement)
        }
        try extendFromSlice(source[(source.startIndex + kept)...], Cloning.self)
    }

    /// Of elements that are `Copy`, the library's specialization: the vector cleared and the
    /// source copied onto it.
    public func copiedInto(_ source: ArraySlice<Held>) throws(Panic) {
        truncate(0)
        try reserve(Swift.UInt(source.count))
        elements.append(contentsOf: source)
    }
}

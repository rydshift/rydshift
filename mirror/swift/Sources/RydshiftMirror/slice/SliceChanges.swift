extension MutSlice {
    /// `clone_from_slice` using an overridden `clone_from`, after its length assertion.
    public func cloneFromSlice<Cloning: CloneWitness>(
        _ source: ArraySlice<T>, _ cloning: Cloning.Type, at location: Location
    ) throws(Panic) where Cloning.Value == T {
        guard source.count == count else {
            try Panics.raise("destination and source slices have different lengths", at: location)
        }
        try lend { (held: inout [T]) throws(Panic) in
            for position in 0..<count {
                try Cloning.cloneFrom(&held[position], source[source.startIndex + position], at: location)
            }
        }
    }

    /// `clone_from_slice` whose `clone_from` is its default, dropping each replaced element.
    public func cloneFromSliceCloned<Cloning: CloneWitness>(
        _ source: ArraySlice<T>, _ cloning: Cloning.Type,
        _ dropping: ((T) throws(Panic) -> Void)? = nil, at location: Location
    ) throws(Panic) where Cloning.Value == T {
        guard source.count == count else {
            try Panics.raise("destination and source slices have different lengths", at: location)
        }
        for position in 0..<count {
            let made = try Cloning.clone(source[source.startIndex + position], at: location)
            let replaced = self[position]
            self[position] = made
            try dropping?(replaced)
        }
    }

    /// `copy_from_slice`: each element of `source` written over the one at its position, the two
    /// of one length, as `len_mismatch_fail` reports where they are not.
    public func copyFromSlice(_ source: ArraySlice<T>, at location: Location) throws(Panic) {
        guard source.count == count else {
            try Panics.raise(
                bytes: Array(
                    "source slice length (\(source.count)) does not match destination slice length (\(count))"
                        .utf8),
                at: location)
        }
        let bounds = start..<(start + count)
        update { (held: inout [T]) in held.replaceSubrange(bounds, with: source) }
    }

    /// `copy_within`: the elements `range` names written over those from `destination` on,
    /// which they may overlap. The range is checked as `slice::range` checks it, then the
    /// destination asserted in the slice, each where it is called.
    public func copyWithin<Bounds: SliceBounds>(
        _ range: Bounds, _ destination: Swift.UInt, at location: Location
    ) throws(Panic) {
        let positions = try range.positions(count, at: location)
        guard destination <= Swift.UInt(count - positions.count) else {
            try Panics.raise("dest is out of bounds", at: location)
        }
        let source = (start + positions.lowerBound)..<(start + positions.upperBound)
        let first = start + Swift.Int(destination)
        update { (held: inout [T]) in
            held.replaceSubrange(first..<(first + source.count), with: Swift.Array(held[source]))
        }
    }

    /// `fill_with`: each element in turn replaced by what `make` makes, the old one dropped with
    /// `dropping` once the new one is written, where the elements have glue.
    public func fillWith(
        _ make: () throws(Panic) -> T, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        for position in 0..<count {
            let made = try make()
            let replaced = self[position]
            self[position] = made
            try dropping?(replaced)
        }
    }

    /// `rotate_right`: the last `k` elements moved to the front, in order, `k` no more than the
    /// length, as Rust's `assert!` holds it.
    public func rotateRight(_ k: Swift.UInt) throws(Panic) {
        guard k <= Swift.UInt(count) else {
            try Panics.raise("assertion failed: k <= self.len()", at: StdLocations.current.library.sliceRotateRight)
        }
        let viewed = shared
        let split = viewed.endIndex - Swift.Int(k)
        let rotated = Swift.Array(viewed[split...]) + Swift.Array(viewed[..<split])
        let bounds = start..<(start + count)
        update { (held: inout [T]) in held.replaceSubrange(bounds, with: rotated) }
    }
}

extension Slices {
    /// `split_first`: the first element and the rest, where there is one.
    public static func splitFirst(_ slice: ArraySlice<T>) -> (T, ArraySlice<T>)? {
        guard let first = slice.first else { return nil }
        return (first, slice.dropFirst())
    }

    /// `split_last`: the last element and the rest, where there is one.
    public static func splitLast(_ slice: ArraySlice<T>) -> (T, ArraySlice<T>)? {
        guard let last = slice.last else { return nil }
        return (last, slice.dropLast())
    }
}

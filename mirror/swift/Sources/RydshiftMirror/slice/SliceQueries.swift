/// What a slice is asked of its elements as Rust's `[T]` asks it: whether it begins or ends with
/// others, by the needle's `ne` on the left, and whether it is sorted, in Rust's chunks.
extension Slices {
    /// `starts_with`: as long as the needle, and `needle == &slice[..n]`.
    public static func startsWith<Compared: PartialEqWitness>(
        _ slice: ArraySlice<Held>, _ needle: ArraySlice<Held>, _ witness: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Value == Held, Compared.Other == Held {
        guard slice.count >= needle.count else { return false }
        return try equal(needle, part(slice, 0..<needle.count), witness)
    }

    /// `ends_with`: as long as the needle, and `needle == &slice[m - n..]`.
    public static func endsWith<Compared: PartialEqWitness>(
        _ slice: ArraySlice<Held>, _ needle: ArraySlice<Held>, _ witness: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Value == Held, Compared.Other == Held {
        guard slice.count >= needle.count else { return false }
        return try equal(needle, part(slice, (slice.count - needle.count)..<slice.count), witness)
    }

    /// `is_sorted`: each pair's `le`, stopping at the first that is not, where the slice is
    /// shorter than a chunk; otherwise every pair of a chunk of 33 is asked before the next,
    /// each chunk overlapping the last by one element, then those after the last whole chunk.
    public static func isSorted<Compared: PartialOrdWitness>(
        _ slice: ArraySlice<Held>, _ witness: Compared.Type
    ) throws(Panic) -> Swift.Bool where Compared.Value == Held, Compared.Other == Held {
        let chunk = 33
        let elements = Array(slice)
        let ordered = { (first: Held, second: Held) throws(Panic) -> Swift.Bool in
            try Compared.le(first, second, at: StdLocations.current.slices.sliceIsSortedCompare)
        }
        guard elements.count >= chunk else { return try sortedFrom(elements, 0, ordered) }
        var start = 0
        while start < elements.count - chunk {
            var sorted = true
            for index in start..<(start + chunk - 1) {
                let pair = try ordered(elements[index], elements[index + 1])
                sorted = sorted && pair
            }
            if !sorted { return false }
            start += chunk - 1
        }
        return try sortedFrom(elements, start, ordered)
    }

    /// `is_sorted_by`: `compare` of each pair, from the front, until one is not ordered.
    public static func isSortedBy(
        _ slice: ArraySlice<Held>, _ compare: (Held, Held) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Swift.Bool {
        try sortedFrom(Array(slice), 0, compare)
    }

    /// Whether `ordered` holds of each pair of `elements` from `start`, until one does not.
    static func sortedFrom(
        _ elements: [Held], _ start: Swift.Int, _ ordered: (Held, Held) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Swift.Bool {
        var index = start
        while index + 1 < elements.count {
            if !(try ordered(elements[index], elements[index + 1])) { return false }
            index += 1
        }
        return true
    }
}

extension MutSlice {
    /// `fill` with a value whose clone is a copy: every element the value.
    public func fill(_ value: Subject) {
        let bounds = start..<(start + count)
        update { (held: inout [Subject]) in
            for index in bounds { held[index] = value }
        }
    }

    /// `fill` whose `clone_from` is its default: clone the value for every element but the last,
    /// then move the value into the last. Replaced elements and an unused value are dropped.
    public func fillCloned<Cloning: CloneWitness>(
        _ value: Subject, _ cloning: Cloning.Type, _ dropping: ((Subject) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Cloning.Value == Subject {
        guard count > 0 else {
            try dropping?(value)
            return
        }
        // A panic before the value moves into the last element drops it; once moved, it does not.
        do {
            for position in 0..<(count - 1) {
                let made = try Cloning.clone(
                    value, at: StdLocations.current.slices.sliceExtendFromSliceClone)
                let replaced = self[position]
                self[position] = made
                try dropping?(replaced)
            }
        } catch let panic {
            if let dropping {
                Panics.unwinding(panic) { () throws(Panic) in try dropping(value) }
            }
            throw panic
        }
        let last = count - 1
        let replaced = self[last]
        self[last] = value
        try dropping?(replaced)
    }

    /// `fill` whose `clone_from` may be overridden: call it in place for every element but the
    /// last, then move the value into the last.
    public func fillFrom<Cloning: CloneWitness>(
        _ value: Subject, _ cloning: Cloning.Type, _ dropping: ((Subject) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Cloning.Value == Subject {
        guard count > 0 else {
            try dropping?(value)
            return
        }
        // A panic before the value moves into the last element drops it; once moved, it does not.
        try lend { (held: inout [Subject]) throws(Panic) in
            do throws(Panic) {
                for position in 0..<(count - 1) {
                    try Cloning.cloneFrom(
                        &held[position], value,
                        at: StdLocations.current.slices.sliceFillCloneFrom)
                }
            } catch let panic {
                if let dropping {
                    Panics.unwinding(panic) { () throws(Panic) in try dropping(value) }
                }
                throw panic
            }
            let last = count - 1
            let replaced = held[last]
            held[last] = value
            try dropping?(replaced)
        }
    }
}

extension Slices {
    /// `repeat`: `count` copies of the slice's elements, one after another, in a vector made with
    /// room for them. A count whose elements a `usize` does not count panics at `repeat`'s
    /// `expect`, and one whose bytes pass `isize::MAX` as `with_capacity` does.
    public static func `repeat`(_ slice: ArraySlice<Held>, _ count: Swift.UInt, _ growth: VecGrowth)
        throws(Panic) -> Vec<Held>
    {
        guard count > 0 else { return Vec(growth: growth) }
        let (capacity, overflowed) = Swift.UInt(slice.count).multipliedReportingOverflow(by: count)
        if overflowed {
            try Panics.raise(
                "capacity overflow", at: StdLocations.current.slices.repeatCapacityOverflow)
        }
        let vector = try Vec<Held>.withCapacity(capacity, growth)
        guard capacity > 0 else { return vector }
        for _ in 0..<count { vector.elements.append(contentsOf: slice) }
        return vector
    }
}

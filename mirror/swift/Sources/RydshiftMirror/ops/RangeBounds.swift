// `RangeBounds` as a witness: the two ends of a range, which a range of the runtime's and a pair
// of bounds give. A borrow of what an end holds is the value, so an end is a `Bound` of it.

/// `RangeBounds<Bounded>` of `Value`. `contains` is the trait's own, which no impl writes.
public protocol RangeBoundsWitness {
    associatedtype Value
    associatedtype Bounded
    static func startBound(_ range: Value) throws(Panic) -> Bound<Bounded>
    static func endBound(_ range: Value) throws(Panic) -> Bound<Bounded>
}

extension RangeBoundsWitness {
    /// Whether `item` is after the start, by `Start`, which compares the start with it, and before
    /// the end, by `Item`, which compares it with the end: the end is not asked where the start
    /// is past the item.
    public static func contains<U, Start: PartialOrdWitness, Item: PartialOrdWitness>(
        _ range: Value, _ item: U, _ start: Start.Type, _ ordering: Item.Type
    ) throws(Panic) -> Swift.Bool
    where Start.Value == Bounded, Start.Other == U, Item.Value == U, Item.Other == Bounded {
        let after: Swift.Bool
        switch try startBound(range) {
        case .Included(let low): after = try Start.le(low, item)
        case .Excluded(let low): after = try Start.lt(low, item)
        case .Unbounded: after = true
        }
        guard after else { return false }
        switch try endBound(range) {
        case .Included(let high): return try Item.le(item, high)
        case .Excluded(let high): return try Item.lt(item, high)
        case .Unbounded: return true
        }
    }
}

/// `RangeBounds` of `(Bound<T>, Bound<T>)` and of `(Bound<&T>, Bound<&T>)`: each bound as it is.
public enum PairRangeBounds<T>: RangeBoundsWitness {
    public typealias Value = (Bound<T>, Bound<T>)
    public typealias Bounded = T

    public static func startBound(_ range: (Bound<T>, Bound<T>)) throws(Panic) -> Bound<T> { range.0 }
    public static func endBound(_ range: (Bound<T>, Bound<T>)) throws(Panic) -> Bound<T> { range.1 }
}

extension RustRange {
    /// `start..end`: from its start, up to and without its end.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RustRange<T>
        public typealias Bounded = T

        public static func startBound(_ range: RustRange<T>) throws(Panic) -> Bound<T> { .Included(range.start) }
        public static func endBound(_ range: RustRange<T>) throws(Panic) -> Bound<T> { .Excluded(range.end) }
    }
}

extension RustRangeInclusive {
    /// `start..=end`: from its start, up to and with its end, which an exhausted range no longer
    /// holds.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RustRangeInclusive<T>
        public typealias Bounded = T

        public static func startBound(_ range: RustRangeInclusive<T>) throws(Panic) -> Bound<T> {
            .Included(range.start)
        }

        public static func endBound(_ range: RustRangeInclusive<T>) throws(Panic) -> Bound<T> {
            range.exhausted ? .Excluded(range.end) : .Included(range.end)
        }
    }
}

extension RustRangeFrom {
    /// `start..`: from its start, with no end.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RustRangeFrom<T>
        public typealias Bounded = T

        public static func startBound(_ range: RustRangeFrom<T>) throws(Panic) -> Bound<T> { .Included(range.start) }
        public static func endBound(_ range: RustRangeFrom<T>) throws(Panic) -> Bound<T> { .Unbounded }
    }
}

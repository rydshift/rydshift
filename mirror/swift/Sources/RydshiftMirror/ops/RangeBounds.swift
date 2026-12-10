// `RangeBounds` as a witness: the two ends of a range, which a range of the runtime's and a pair
// of bounds give. A borrow of what an end holds is the value, so an end is a `Bound` of it.

/// `RangeBounds<Bounded>` of `Value`. `contains` is the trait's own unless an impl writes its
/// own, which takes the witnesses of the trait's bounds of it in the order it declares them:
/// each `PartialOrd`, then the `PartialEq` it extends.
public protocol RangeBoundsWitness {
    associatedtype Value
    associatedtype Bounded
    static func startBound(_ range: Value) throws(Panic) -> Bound<Bounded>
    static func endBound(_ range: Value) throws(Panic) -> Bound<Bounded>
    static func contains<
        Output, Start: PartialOrdWitness, StartEq: PartialEqWitness, Item: PartialOrdWitness,
        ItemEq: PartialEqWitness
    >(
        _ range: Value, _ item: Output, _ start: Start.Type, _ startEq: StartEq.Type,
        _ ordering: Item.Type, _ itemEq: ItemEq.Type
    ) throws(Panic) -> Swift.Bool
    where Start.Value == Bounded, Start.Other == Output, StartEq.Value == Bounded, StartEq.Other == Output,
        Item.Value == Output, Item.Other == Bounded, ItemEq.Value == Output, ItemEq.Other == Bounded
}

extension RangeBoundsWitness {
    /// Whether `item` is after the start, by `Start`, which compares the start with it, and before
    /// the end, by `Item`, which compares it with the end: the end is not asked where the start
    /// is past the item.
    public static func contains<
        Output, Start: PartialOrdWitness, StartEq: PartialEqWitness, Item: PartialOrdWitness,
        ItemEq: PartialEqWitness
    >(
        _ range: Value, _ item: Output, _ start: Start.Type, _ startEq: StartEq.Type,
        _ ordering: Item.Type, _ itemEq: ItemEq.Type
    ) throws(Panic) -> Swift.Bool
    where Start.Value == Bounded, Start.Other == Output, StartEq.Value == Bounded, StartEq.Other == Output,
        Item.Value == Output, Item.Other == Bounded, ItemEq.Value == Output, ItemEq.Other == Bounded {
        let after: Swift.Bool
        switch try startBound(range) {
        case .Included(let low):
            after = try Start.le(
                low, item, at: StdLocations.current.library.rangeBoundsContainsIncludedStart)
        case .Excluded(let low):
            after = try Start.lt(
                low, item, at: StdLocations.current.library.rangeBoundsContainsExcludedStart)
        case .Unbounded: after = true
        }
        guard after else { return false }
        switch try endBound(range) {
        case .Included(let high):
            return try Item.le(
                item, high, at: StdLocations.current.library.rangeBoundsContainsIncludedEnd)
        case .Excluded(let high):
            return try Item.lt(
                item, high, at: StdLocations.current.library.rangeBoundsContainsExcludedEnd)
        case .Unbounded: return true
        }
    }
}

/// `RangeBounds` of `(Bound<T>, Bound<T>)` and of `(Bound<&T>, Bound<&T>)`: each bound as it is.
public enum PairRangeBounds<Element>: RangeBoundsWitness {
    public typealias Value = (Bound<Element>, Bound<Element>)
    public typealias Bounded = Element

    public static func startBound(_ range: (Bound<Element>, Bound<Element>)) throws(Panic) -> Bound<Element> { range.0 }
    public static func endBound(_ range: (Bound<Element>, Bound<Element>)) throws(Panic) -> Bound<Element> { range.1 }
}

extension RustRange {
    /// `start..end`: from its start, up to and without its end.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RustRange<Subject>
        public typealias Bounded = Subject

        public static func startBound(_ range: RustRange<Subject>) throws(Panic) -> Bound<Subject> { .Included(range.start) }
        public static func endBound(_ range: RustRange<Subject>) throws(Panic) -> Bound<Subject> { .Excluded(range.end) }
    }
}

extension RustRangeInclusive {
    /// `start..=end`: from its start, up to and with its end, which an exhausted range no longer
    /// holds.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RustRangeInclusive<Subject>
        public typealias Bounded = Subject

        public static func startBound(_ range: RustRangeInclusive<Subject>) throws(Panic) -> Bound<Subject> {
            .Included(range.start)
        }

        public static func endBound(_ range: RustRangeInclusive<Subject>) throws(Panic) -> Bound<Subject> {
            range.exhausted ? .Excluded(range.end) : .Included(range.end)
        }
    }
}

extension RustRangeFrom {
    /// `start..`: from its start, with no end.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RustRangeFrom<Subject>
        public typealias Bounded = Subject

        public static func startBound(_ range: RustRangeFrom<Subject>) throws(Panic) -> Bound<Subject> { .Included(range.start) }
        public static func endBound(_ range: RustRangeFrom<Subject>) throws(Panic) -> Bound<Subject> { .Unbounded }
    }
}

extension ValueRange {
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = ValueRange<Element>
        public typealias Bounded = Element

        public static func startBound(_ range: ValueRange<Element>) throws(Panic) -> Bound<Element> { .Included(range.start) }
        public static func endBound(_ range: ValueRange<Element>) throws(Panic) -> Bound<Element> { .Excluded(range.end) }
    }
}

extension ValueRangeInclusive {
    /// One an iterator exhausted holds its end no longer.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = ValueRangeInclusive<Element>
        public typealias Bounded = Element

        public static func startBound(_ range: ValueRangeInclusive<Element>) throws(Panic) -> Bound<Element> {
            .Included(range.start)
        }

        public static func endBound(_ range: ValueRangeInclusive<Element>) throws(Panic) -> Bound<Element> {
            range.exhausted ? .Excluded(range.end) : .Included(range.end)
        }
    }
}

extension ValueRangeFrom {
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = ValueRangeFrom<Element>
        public typealias Bounded = Element

        public static func startBound(_ range: ValueRangeFrom<Element>) throws(Panic) -> Bound<Element> { .Included(range.start) }
        public static func endBound(_ range: ValueRangeFrom<Element>) throws(Panic) -> Bound<Element> { .Unbounded }
    }
}

extension RustRangeTo {
    /// `..end`: with no start, up to and without its end.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RustRangeTo<Element>
        public typealias Bounded = Element

        public static func startBound(_ range: RustRangeTo<Element>) throws(Panic) -> Bound<Element> { .Unbounded }
        public static func endBound(_ range: RustRangeTo<Element>) throws(Panic) -> Bound<Element> { .Excluded(range.end) }
    }
}

extension RustRangeToInclusive {
    /// `..=end`: with no start, up to and with its end.
    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RustRangeToInclusive<Element>
        public typealias Bounded = Element

        public static func startBound(_ range: RustRangeToInclusive<Element>) throws(Panic) -> Bound<Element> { .Unbounded }
        public static func endBound(_ range: RustRangeToInclusive<Element>) throws(Panic) -> Bound<Element> { .Included(range.end) }
    }
}

extension RustRangeFull {
    /// `..`: `RangeBounds<T>` for every `T`, with neither end.
    public enum RangeBounds<Element>: RangeBoundsWitness {
        public typealias Value = RustRangeFull
        public typealias Bounded = Element

        public static func startBound(_ range: RustRangeFull) throws(Panic) -> Bound<Element> { .Unbounded }
        public static func endBound(_ range: RustRangeFull) throws(Panic) -> Bound<Element> { .Unbounded }
    }
}

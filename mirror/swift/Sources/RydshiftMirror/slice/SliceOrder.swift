/// Rust's lexicographic order of slices: the elements compared in turn, then the lengths
/// (`slice/cmp.rs`'s `chaining_impl`).
enum SliceOrder {
    /// `SlicePartialOrd::partial_compare`: each pair's `partial_cmp` until one is not `Equal`.
    static func partialCompare<Element: PartialOrdWitness>(
        _ value: ArraySlice<Element.Value>, _ other: ArraySlice<Element.Other>, _ witness: Element.Type
    ) throws(Panic) -> Ordering? {
        for (left, right) in zip(value, other) {
            let ordering = try Element.partialCmp(
                left, right, at: StdLocations.current.slices.slicePartialCompareElement)
            if ordering != .Equal { return ordering }
        }
        return Ordering.of(value.count, other.count)
    }

    /// `SliceOrd::compare`: each pair's `cmp` until one is not `Equal`.
    static func compare<Element: OrdWitness>(
        _ value: ArraySlice<Element.Value>, _ other: ArraySlice<Element.Value>, _ witness: Element.Type
    ) throws(Panic) -> Ordering {
        for (left, right) in zip(value, other) {
            let ordering = try Element.cmp(left, right)
            if ordering != .Equal { return ordering }
        }
        return Ordering.of(value.count, other.count)
    }

    /// `SliceChain::chaining_less`: each pair's own, then the lengths'.
    static func chainingLess<Element: PartialOrdWitness>(
        _ value: ArraySlice<Element.Value>, _ other: ArraySlice<Element.Other>, _ witness: Element.Type
    ) throws(Panic) -> Swift.Bool? {
        for (left, right) in zip(value, other) {
            if let decided = try Element.chainingLess(left, right) { return decided }
        }
        return value.count == other.count ? nil : value.count < other.count
    }

    static func chainingGreater<Element: PartialOrdWitness>(
        _ value: ArraySlice<Element.Value>, _ other: ArraySlice<Element.Other>, _ witness: Element.Type
    ) throws(Panic) -> Swift.Bool? {
        for (left, right) in zip(value, other) {
            if let decided = try Element.chainingGreater(left, right) { return decided }
        }
        return value.count == other.count ? nil : value.count > other.count
    }
}

extension Slices {
    /// `PartialOrd` of slices, whose every comparison is the slices' own: `lt` and `le` of the
    /// elements' `__chaining_less`, `gt` and `ge` of their `__chaining_greater`.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == Held {
        public typealias Value = ArraySlice<Held>
        public typealias Other = ArraySlice<Element.Other>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try SliceOrder.partialCompare(value, other, Element.self)
        }

        public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try SliceOrder.chainingLess(value, other, Element.self)
        }

        public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try SliceOrder.chainingGreater(value, other, Element.self)
        }

        public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try chainingLess(value, other) == true
        }

        public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try chainingLess(value, other) != false
        }

        public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try chainingGreater(value, other) == true
        }

        public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try chainingGreater(value, other) != false
        }
    }

    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == Held {
        public typealias Value = ArraySlice<Held>
        public typealias Comparing = PartialOrd<Element.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try SliceOrder.compare(value, other, Element.self)
        }
    }
}

extension Vec {
    /// `PartialOrd` of vectors: only `partial_cmp`, the slices', and every other comparison
    /// Rust's default of it.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == Held {
        public typealias Value = Vec<Held>
        public typealias Other = Vec<Element.Other>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try SliceOrder.partialCompare(value.elements[...], other.elements[...], Element.self)
        }
    }

    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == Held {
        public typealias Value = Vec<Held>
        public typealias Comparing = PartialOrd<Element.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try SliceOrder.compare(value.elements[...], other.elements[...], Element.self)
        }
    }
}

// A value the standard library takes as `impl RangeBounds` that is no range of the runtime's: a
// pair of bounds, a range of the crate's or one generic code is handed. Its ends are asked of its
// impl when the library reads them, as Rust's are.

/// What the standard library takes as `impl RangeBounds<T>`, by the ends its impl gives.
public struct RangeView<T> {
    let start: () throws(Panic) -> Bound<T>
    let end: () throws(Panic) -> Bound<T>

    /// `range`, asked its ends by `Ranged`.
    public init<Ranged: RangeBoundsWitness>(_ range: Ranged.Value, _ ranged: Ranged.Type)
    where Ranged.Bounded == T {
        start = { () throws(Panic) -> Bound<T> in try Ranged.startBound(range) }
        end = { () throws(Panic) -> Bound<T> in try Ranged.endBound(range) }
    }

    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RangeView<T>
        public typealias Bounded = T

        public static func startBound(_ range: RangeView<T>) throws(Panic) -> Bound<T> { try range.start() }
        public static func endBound(_ range: RangeView<T>) throws(Panic) -> Bound<T> { try range.end() }
    }
}

/// What a `drain` names by the range: its start is asked first, then its end, as `slice::range`
/// asks them, and the end is checked first.
extension RangeView: SliceBounds where T == Swift.UInt {
    public func positions(_ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int> {
        let first = try start()
        return try SliceRange.bounded(first, try end(), length)
    }
}

// A value the standard library takes as `impl RangeBounds` that is no range of the runtime's: a
// pair of bounds, a range of the crate's or one generic code is handed. Its ends are asked of its
// impl when the library reads them, as Rust's are.

/// What the standard library takes as `impl RangeBounds<T>`, by the ends its impl gives.
public struct RangeView<Element> {
    let start: () throws(Panic) -> Bound<Element>
    let end: () throws(Panic) -> Bound<Element>
    let dropping: RangeViewDrop

    /// `range`, asked its ends by `Ranged`.
    public init<Ranged: RangeBoundsWitness>(
        _ range: Ranged.Value, _ ranged: Ranged.Type,
        _ dropRange: ((Ranged.Value) throws(Panic) -> Void)? = nil
    )
    where Ranged.Bounded == Element {
        start = { () throws(Panic) -> Bound<Element> in try Ranged.startBound(range) }
        end = { () throws(Panic) -> Bound<Element> in try Ranged.endBound(range) }
        dropping = RangeViewDrop { () throws(Panic) in try dropRange?(range) }
    }

    /// Reads both ends and then drops the range, before its consumer checks either end.
    public func bounds() throws(Panic) -> (Bound<Element>, Bound<Element>) {
        try Panics.withCleanup(
            { () throws(Panic) in
                let lower = try start()
                let upper = try end()
                return (lower, upper)
            },
            { () throws(Panic) in try dropping.drop() }
        )
    }

    public enum RangeBounds: RangeBoundsWitness {
        public typealias Value = RangeView<Element>
        public typealias Bounded = Element

        public static func startBound(_ range: RangeView<Element>) throws(Panic) -> Bound<Element> { try range.start() }
        public static func endBound(_ range: RangeView<Element>) throws(Panic) -> Bound<Element> { try range.end() }
    }
}

/// What a `drain` names by the range: its start is asked first, then its end, as `slice::range`
/// asks them, and the end is checked first.
extension RangeView: SliceBounds where Element == Swift.UInt {
    public func positions(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        // `slice::range` takes the range by value and checks its ends in its tail, so the range
        // drops once they are checked, as the check's panic unwinds too.
        try Panics.withCleanup(
            { () throws(Panic) in try SliceRange.bounded(try start(), try end(), length, at: location) },
            { () throws(Panic) in try dropping.drop() }
        )
    }
}

/// The range's drop, run at most once.
final class RangeViewDrop {
    var run: (() throws(Panic) -> Void)?

    init(_ run: @escaping () throws(Panic) -> Void) {
        self.run = run
    }

    func drop() throws(Panic) {
        guard let run else { return }
        self.run = nil
        try run()
    }
}

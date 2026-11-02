/// `Step`: a type a range steps through, an integer or a `char`, as Rust's impls of it count.
public protocol RustStep: Comparable {
    /// How many steps there are from `start` up to `end`, which is not before it, as
    /// `Step::steps_between` counts them: none where that is more than a `usize` holds.
    static func stepsBetween(_ start: Self, _ end: Self) -> Swift.UInt?
    /// `Step::forward_checked`: `count` steps on from `start`, where that is a value of the type.
    static func forwardChecked(_ start: Self, _ count: Swift.UInt) -> Self?
    /// `Step::backward_checked`.
    static func backwardChecked(_ start: Self, _ count: Swift.UInt) -> Self?
    /// `Step::forward_overflowing`: `count` steps on from `start`, and whether that passed the
    /// type's last value, which an integer wraps around and a `char` stops at.
    static func forwardOverflowing(_ start: Self, _ count: Swift.UInt) -> (Self, Swift.Bool)
    /// `Step::backward_overflowing`.
    static func backwardOverflowing(_ start: Self, _ count: Swift.UInt) -> (Self, Swift.Bool)
    /// One step on from `value`, which is before a value of the type: `forward_unchecked(1)`.
    static func successor(_ value: Self) -> Self
    /// One step back from `value`, which is after a value of the type.
    static func predecessor(_ value: Self) -> Self
    /// How a range of the type may be read by position: Rust reads one of integers to 64 bits
    /// so (`TrustedRandomAccess`), and any other in order.
    static var rangeAccess: Access { get }
    /// The value `index` steps on from `start`, which a range read by position holds.
    static func offset(_ start: Self, _ index: Swift.UInt) -> Self
    /// `Step::forward`: `count` steps on from `start`, where passing the type's last value panics,
    /// as an integer's does only under `checks`, wrapping otherwise.
    static func forward(_ start: Self, _ count: Swift.UInt, _ checks: OverflowChecks) throws(Panic) -> Self
}

/// Whether the program checks integer overflow: what a function of the standard library marked
/// `#[rustc_inherit_overflow_checks]` does as the code that calls it does.
public enum OverflowChecks: Sendable {
    case checked
    case wrapping
}

extension RustStep where Self: FixedWidthInteger {
    public static func forward(_ start: Self, _ count: Swift.UInt, _ checks: OverflowChecks) throws(Panic) -> Self {
        try forward(start, count, checks, at: StdLocations.current.iterators.stepForward)
    }

    @inlinable
    public static func stepsBetween(_ start: Self, _ end: Self) -> Swift.UInt? {
        // In two's complement the difference of the bits is the distance, which is below 2^bits.
        Swift.UInt(exactly: Magnitude(truncatingIfNeeded: end) &- Magnitude(truncatingIfNeeded: start))
    }

    @inlinable
    public static func forwardChecked(_ start: Self, _ count: Swift.UInt) -> Self? {
        guard let step = Magnitude(exactly: count) else { return nil }
        let room = Magnitude(truncatingIfNeeded: max) &- Magnitude(truncatingIfNeeded: start)
        guard step <= room else { return nil }
        return Self(truncatingIfNeeded: Magnitude(truncatingIfNeeded: start) &+ step)
    }

    @inlinable
    public static func backwardChecked(_ start: Self, _ count: Swift.UInt) -> Self? {
        guard let step = Magnitude(exactly: count) else { return nil }
        let room = Magnitude(truncatingIfNeeded: start) &- Magnitude(truncatingIfNeeded: min)
        guard step <= room else { return nil }
        return Self(truncatingIfNeeded: Magnitude(truncatingIfNeeded: start) &- step)
    }

    @inlinable
    public static func forwardOverflowing(_ start: Self, _ count: Swift.UInt) -> (Self, Swift.Bool) {
        guard let step = Magnitude(exactly: count) else {
            return (start &+ Self(truncatingIfNeeded: count), true)
        }
        let room = Magnitude(truncatingIfNeeded: max) &- Magnitude(truncatingIfNeeded: start)
        return (Self(truncatingIfNeeded: Magnitude(truncatingIfNeeded: start) &+ step), step > room)
    }

    @inlinable
    public static func backwardOverflowing(_ start: Self, _ count: Swift.UInt) -> (Self, Swift.Bool) {
        guard let step = Magnitude(exactly: count) else {
            return (start &- Self(truncatingIfNeeded: count), true)
        }
        let room = Magnitude(truncatingIfNeeded: start) &- Magnitude(truncatingIfNeeded: min)
        return (Self(truncatingIfNeeded: Magnitude(truncatingIfNeeded: start) &- step), step > room)
    }

    @inlinable
    public static func successor(_ value: Self) -> Self { value &+ 1 }

    @inlinable
    public static func predecessor(_ value: Self) -> Self { value &- 1 }

    public static var rangeAccess: Access { bitWidth <= 64 ? .coercible : .sequential }

    @inlinable
    public static func offset(_ start: Self, _ index: Swift.UInt) -> Self {
        Self(truncatingIfNeeded: Magnitude(truncatingIfNeeded: start) &+ Magnitude(truncatingIfNeeded: index))
    }

    /// `start.wrapping_add(n as Self)`, after `Self::MAX + 1` where it overflows.
    public static func forward(_ start: Self, _ count: Swift.UInt, _ checks: OverflowChecks, at location: Location) throws(Panic) -> Self {
        if checks == .checked && forwardChecked(start, count) == nil {
            try Panics.raise("attempt to add with overflow", at: location)
        }
        return start &+ Self(truncatingIfNeeded: count)
    }
}

extension Int8: RustStep {}
extension Int16: RustStep {}
extension Int32: RustStep {}
extension Int64: RustStep {}
extension Int128: RustStep {}
extension Int: RustStep {}
extension UInt8: RustStep {}
extension UInt16: RustStep {}
extension UInt32: RustStep {}
extension UInt64: RustStep {}
extension UInt128: RustStep {}
extension UInt: RustStep {}

/// `Step` of `char`, Rust's: the surrogates, which are no `char`, are stepped over, and a step
/// past `char::MAX` stops there.
extension Unicode.Scalar: RustStep {
    public static func forward(
        _ start: Unicode.Scalar, _ count: Swift.UInt, _ checks: OverflowChecks
    ) throws(Panic) -> Unicode.Scalar {
        try forward(start, count, checks, at: StdLocations.current.iterators.stepForward)
    }

    /// The first surrogate, and how many there are.
    static let surrogates: (start: UInt32, count: UInt32) = (0xD800, 0x800)

    /// The scalar of `raw`, which is one: it is no surrogate and not past `char::MAX`.
    static func scalar(_ raw: UInt32) -> Unicode.Scalar {
        Unicode.Scalar(raw) ?? "\0"
    }

    public static func stepsBetween(_ start: Unicode.Scalar, _ end: Unicode.Scalar) -> Swift.UInt? {
        let count = end.value - start.value
        let gap = surrogates.start
        let spans = start.value < gap && gap + surrogates.count <= end.value
        return Swift.UInt(exactly: spans ? count - surrogates.count : count)
    }

    public static func forwardChecked(_ start: Unicode.Scalar, _ count: Swift.UInt) -> Unicode.Scalar? {
        guard var reached = UInt32.forwardChecked(start.value, count) else { return nil }
        if start.value < surrogates.start && surrogates.start <= reached {
            guard let past = UInt32.forwardChecked(reached, Swift.UInt(surrogates.count)) else {
                return nil
            }
            reached = past
        }
        return reached <= 0x10FFFF ? scalar(reached) : nil
    }

    public static func backwardChecked(_ start: Unicode.Scalar, _ count: Swift.UInt) -> Unicode.Scalar? {
        guard var reached = UInt32.backwardChecked(start.value, count) else { return nil }
        let after = surrogates.start + surrogates.count
        if start.value >= after && after > reached {
            guard let before = UInt32.backwardChecked(reached, Swift.UInt(surrogates.count)) else {
                return nil
            }
            reached = before
        }
        return scalar(reached)
    }

    public static func forwardOverflowing(_ start: Unicode.Scalar, _ count: Swift.UInt) -> (Unicode.Scalar, Swift.Bool) {
        guard let reached = forwardChecked(start, count) else { return (scalar(0x10FFFF), true) }
        return (reached, false)
    }

    public static func backwardOverflowing(_ start: Unicode.Scalar, _ count: Swift.UInt) -> (Unicode.Scalar, Swift.Bool) {
        guard let reached = backwardChecked(start, count) else { return ("\0", true) }
        return (reached, false)
    }

    public static func successor(_ value: Unicode.Scalar) -> Unicode.Scalar {
        value.value + 1 == surrogates.start
            ? scalar(surrogates.start + surrogates.count) : scalar(value.value + 1)
    }

    public static func predecessor(_ value: Unicode.Scalar) -> Unicode.Scalar {
        value.value == surrogates.start + surrogates.count
            ? scalar(surrogates.start - 1) : scalar(value.value - 1)
    }

    public static var rangeAccess: Access { .sequential }

    /// `Step::forward`'s default, which panics past `char::MAX` whatever the program checks.
    public static func forward(_ start: Unicode.Scalar, _ count: Swift.UInt, _ checks: OverflowChecks, at location: Location) throws(Panic)
        -> Unicode.Scalar
    {
        guard let reached = forwardChecked(start, count) else {
            try Panics.raise("overflow in `Step::forward`", at: location)
        }
        return reached
    }

    public static func offset(_ start: Unicode.Scalar, _ index: Swift.UInt) -> Unicode.Scalar {
        forwardChecked(start, index) ?? start
    }
}

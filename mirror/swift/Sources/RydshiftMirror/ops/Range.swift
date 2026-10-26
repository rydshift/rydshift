/// How many steps there are from `start` up to `end`, which is past it, as `Step::steps_between`
/// counts them: none where that is more than a `usize` holds.
@inlinable
func stepsBetween<T: FixedWidthInteger>(_ start: T, _ end: T) -> Swift.UInt? {
    // In two's complement the difference of the bits is the distance, which is below 2^bits.
    Swift.UInt(exactly: T.Magnitude(truncatingIfNeeded: end) &- T.Magnitude(truncatingIfNeeded: start))
}

/// `Step::forward_checked`: `count` steps on from `start`, where that is a value of `T`.
@inlinable
func forwardChecked<T: FixedWidthInteger>(_ start: T, _ count: Swift.UInt) -> T? {
    guard let step = T.Magnitude(exactly: count) else { return nil }
    let room = T.Magnitude(truncatingIfNeeded: T.max) &- T.Magnitude(truncatingIfNeeded: start)
    guard step <= room else { return nil }
    return T(truncatingIfNeeded: T.Magnitude(truncatingIfNeeded: start) &+ step)
}

/// `Step::backward_checked`.
@inlinable
func backwardChecked<T: FixedWidthInteger>(_ start: T, _ count: Swift.UInt) -> T? {
    guard let step = T.Magnitude(exactly: count) else { return nil }
    let room = T.Magnitude(truncatingIfNeeded: start) &- T.Magnitude(truncatingIfNeeded: T.min)
    guard step <= room else { return nil }
    return T(truncatingIfNeeded: T.Magnitude(truncatingIfNeeded: start) &- step)
}

/// `Step::forward_overflowing`: `count` steps on from `start`, wrapping, and whether that
/// passed the type's last value.
@inlinable
func forwardOverflowing<T: FixedWidthInteger>(_ start: T, _ count: Swift.UInt) -> (T, Swift.Bool) {
    guard let step = T.Magnitude(exactly: count) else {
        return (start &+ T(truncatingIfNeeded: count), true)
    }
    let room = T.Magnitude(truncatingIfNeeded: T.max) &- T.Magnitude(truncatingIfNeeded: start)
    return (T(truncatingIfNeeded: T.Magnitude(truncatingIfNeeded: start) &+ step), step > room)
}

/// `Step::backward_overflowing`.
@inlinable
func backwardOverflowing<T: FixedWidthInteger>(_ start: T, _ count: Swift.UInt) -> (T, Swift.Bool) {
    guard let step = T.Magnitude(exactly: count) else {
        return (start &- T(truncatingIfNeeded: count), true)
    }
    let room = T.Magnitude(truncatingIfNeeded: start) &- T.Magnitude(truncatingIfNeeded: T.min)
    return (T(truncatingIfNeeded: T.Magnitude(truncatingIfNeeded: start) &- step), step > room)
}

/// `start..end` of integers, which is its own iterator: stepping it moves its `start`.
public final class RustRange<T: FixedWidthInteger>: Iter<T> {
    public var start: T
    public var end: T

    public init(_ start: T, _ end: T) {
        self.start = start
        self.end = end
    }

    override public func next() throws(Panic) -> T? {
        guard start < end else { return nil }
        defer { start &+= 1 }
        return start
    }

    override public func nextBack() throws(Panic) -> T? {
        guard start < end else { return nil }
        end &-= 1
        return end
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> T? {
        if let reached = forwardChecked(start, index), reached < end {
            start = reached &+ 1
            return reached
        }
        start = end
        return nil
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> T? {
        if let reached = backwardChecked(end, index), reached > start {
            end = reached &- 1
            return end
        }
        end = start
        return nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        guard start < end else { return (0, 0) }
        guard let steps = stepsBetween(start, end) else { return (Swift.UInt.max, nil) }
        return (steps, steps)
    }

    public func contains(_ value: T) -> Swift.Bool {
        start <= value && value < end
    }

    public var isEmpty: Swift.Bool {
        !(start < end)
    }

    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = RustRange<T>

        public static func fmt(_ value: RustRange<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try Element.fmt(value.start, formatter) { return .err(error) }
            if case .err(let error) = try formatter.written(Array("..".utf8)) { return .err(error) }
            return try Element.fmt(value.end, formatter)
        }
    }

    public enum Clone: CloneWitness {
        public typealias Value = RustRange<T>

        public static func clone(_ value: RustRange<T>) throws(Panic) -> RustRange<T> {
            RustRange(value.start, value.end)
        }
    }

    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRange<T>
        public typealias Other = RustRange<T>

        public static func eq(_ value: RustRange<T>, _ other: RustRange<T>) throws(Panic) -> Swift.Bool {
            value.start == other.start && value.end == other.end
        }
    }
}

/// `start..=end` of integers. It steps its ends past each other, and is exhausted once a step
/// overflows, which it keeps beside its ends, as Rust's does.
public final class RustRangeInclusive<T: FixedWidthInteger>: Iter<T> {
    public var start: T
    public var end: T
    var exhausted = false

    public init(_ start: T, _ end: T) {
        self.start = start
        self.end = end
    }

    override public func next() throws(Panic) -> T? {
        guard !isEmpty else { return nil }
        let given = start
        (start, exhausted) = forwardOverflowing(start, 1)
        return given
    }

    override public func nextBack() throws(Panic) -> T? {
        guard !isEmpty else { return nil }
        let given = end
        (end, exhausted) = backwardOverflowing(end, 1)
        return given
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> T? {
        guard !isEmpty else { return nil }
        let (reached, overflowed) = forwardOverflowing(start, index)
        let (after, passed) = forwardOverflowing(reached, 1)
        start = after
        exhausted = overflowed || passed
        return !overflowed && reached <= end ? reached : nil
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> T? {
        guard !isEmpty else { return nil }
        let (reached, overflowed) = backwardOverflowing(end, index)
        let (before, passed) = backwardOverflowing(reached, 1)
        end = before
        exhausted = overflowed || passed
        return !overflowed && reached >= start ? reached : nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        guard !isEmpty else { return (0, 0) }
        guard let steps = stepsBetween(start, end) else { return (Swift.UInt.max, nil) }
        return (saturatingAdd(steps, 1), checkedAdd(steps, 1))
    }

    /// Once exhausted it contains nothing, whatever its ends became.
    public func contains(_ value: T) -> Swift.Bool {
        !exhausted && start <= value && value <= end
    }

    public var isEmpty: Swift.Bool {
        exhausted || !(start <= end)
    }

    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = RustRangeInclusive<T>

        public static func fmt(_ value: RustRangeInclusive<T>, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            if case .err(let error) = try Element.fmt(value.start, formatter) { return .err(error) }
            if case .err(let error) = try formatter.written(Array("..=".utf8)) { return .err(error) }
            if case .err(let error) = try Element.fmt(value.end, formatter) { return .err(error) }
            if value.exhausted { return try formatter.written(Array(" (exhausted)".utf8)) }
            return .ok(())
        }
    }

    public enum Clone: CloneWitness {
        public typealias Value = RustRangeInclusive<T>

        public static func clone(_ value: RustRangeInclusive<T>) throws(Panic) -> RustRangeInclusive<T> {
            let copy = RustRangeInclusive(value.start, value.end)
            copy.exhausted = value.exhausted
            return copy
        }
    }
}

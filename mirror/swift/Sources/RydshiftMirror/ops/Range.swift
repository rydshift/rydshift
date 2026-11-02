/// `start..end` of integers or `char`s, which is its own iterator: stepping it moves its `start`.
public final class RustRange<T: RustStep>: Iter<T> {
    public var start: T
    public var end: T

    public init(_ start: T, _ end: T) {
        self.start = start
        self.end = end
    }

    override public func next() throws(Panic) -> T? {
        guard start < end else { return nil }
        defer { start = T.successor(start) }
        return start
    }

    override public func nextBack() throws(Panic) -> T? {
        guard start < end else { return nil }
        end = T.predecessor(end)
        return end
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> T? {
        if let reached = T.forwardChecked(start, index), reached < end {
            start = T.successor(reached)
            return reached
        }
        start = end
        return nil
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> T? {
        if let reached = T.backwardChecked(end, index), reached > start {
            end = T.predecessor(reached)
            return end
        }
        end = start
        return nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        guard start < end else { return (0, 0) }
        guard let steps = T.stepsBetween(start, end) else { return (Swift.UInt.max, nil) }
        return (steps, steps)
    }

    override public var trustedLen: Swift.Bool { true }
    override public var access: Access { T.rangeAccess }
    override public var sideEffects: Swift.Bool { false }

    override public func item(at index: Swift.UInt) throws(Panic) -> T {
        T.offset(start, index)
    }

    /// What is left of `count` once it has stepped as far as it holds.
    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard start < end else { return count }
        let available = T.stepsBetween(start, end) ?? Swift.UInt.max
        let taken = Swift.min(available, count)
        start = T.forwardChecked(start, taken) ?? end
        return count - taken
    }

    override public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard start < end else { return count }
        let available = T.stepsBetween(start, end) ?? Swift.UInt.max
        let taken = Swift.min(available, count)
        end = T.backwardChecked(end, taken) ?? start
        return count - taken
    }

    override public func count() throws(Panic) -> Swift.UInt {
        guard start < end else { return 0 }
        guard let steps = T.stepsBetween(start, end) else {
            try Panics.raise("count overflowed usize", at: StdLocations.current.iterators.rangeCountOverflow)
        }
        return steps
    }

    override public func last() throws(Panic) -> T? { try nextBack() }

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

        public static func clone(_ value: RustRange<T>, at location: Location) throws(Panic) -> RustRange<T> {
            RustRange(value.start, value.end)
        }
    }

    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRange<T>
        public typealias Other = RustRange<T>

        public static func eq(_ value: RustRange<T>, _ other: RustRange<T>, at location: Location) throws(Panic) -> Swift.Bool {
            value.start == other.start && value.end == other.end
        }
    }

    /// The derived `Hash`: the start, then the end.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = RustRange<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRange<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
            try Held.hash(value.end, state, hashing)
        }
    }

    /// The derived `Default`: each end its bound's default, the start first.
    public enum Default<Bound: DefaultWitness>: DefaultWitness where Bound.Value == T {
        public typealias Value = RustRange<T>

        public static func `default`() throws(Panic) -> RustRange<T> {
            let start = try Bound.default()
            return RustRange(start, try Bound.default())
        }
    }
}

/// `start..=end` of integers or `char`s. It steps its ends past each other, and is exhausted once
/// a step overflows, which it keeps beside its ends, as Rust's does.
public final class RustRangeInclusive<T: RustStep>: Iter<T> {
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
        (start, exhausted) = T.forwardOverflowing(start, 1)
        return given
    }

    override public func nextBack() throws(Panic) -> T? {
        guard !isEmpty else { return nil }
        let given = end
        (end, exhausted) = T.backwardOverflowing(end, 1)
        return given
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> T? {
        guard !isEmpty else { return nil }
        let (reached, overflowed) = T.forwardOverflowing(start, index)
        let (after, passed) = T.forwardOverflowing(reached, 1)
        start = after
        exhausted = overflowed || passed
        return !overflowed && reached <= end ? reached : nil
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> T? {
        guard !isEmpty else { return nil }
        let (reached, overflowed) = T.backwardOverflowing(end, index)
        let (before, passed) = T.backwardOverflowing(reached, 1)
        end = before
        exhausted = overflowed || passed
        return !overflowed && reached >= start ? reached : nil
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        guard !isEmpty else { return (0, 0) }
        guard let steps = T.stepsBetween(start, end) else { return (Swift.UInt.max, nil) }
        return (saturatingAdd(steps, 1), checkedAdd(steps, 1))
    }

    override public var trustedLen: Swift.Bool { true }

    override public func count() throws(Panic) -> Swift.UInt {
        guard !isEmpty else { return 0 }
        guard let steps = T.stepsBetween(start, end), let counted = checkedAdd(steps, 1) else {
            try Panics.raise("count overflowed usize", at: StdLocations.current.iterators.rangeCountOverflow)
        }
        return counted
    }

    override public func last() throws(Panic) -> T? { try nextBack() }

    /// As Rust's: each item but the last steps its start, and the last exhausts it.
    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, T) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard !isEmpty else { return .proceed(initial) }
        var accumulated = initial
        while start < end {
            let current = start
            start = T.successor(start)
            switch try folder(accumulated, current) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        exhausted = true
        if start == end { return try folder(accumulated, start) }
        return .proceed(accumulated)
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, T) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard !isEmpty else { return .proceed(initial) }
        var accumulated = initial
        while start < end {
            let current = end
            end = T.predecessor(end)
            switch try folder(accumulated, current) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        exhausted = true
        if start == end { return try folder(accumulated, start) }
        return .proceed(accumulated)
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, T) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryFold(initial) { (accumulated: Accumulated, item: T) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, T) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryRfold(initial) { (accumulated: Accumulated, item: T) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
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

        public static func clone(_ value: RustRangeInclusive<T>, at location: Location) throws(Panic) -> RustRangeInclusive<T> {
            let copy = RustRangeInclusive(value.start, value.end)
            copy.exhausted = value.exhausted
            return copy
        }
    }

    /// The derived `PartialEq`: the ends, then whether each is exhausted.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRangeInclusive<T>
        public typealias Other = RustRangeInclusive<T>

        public static func eq(_ value: RustRangeInclusive<T>, _ other: RustRangeInclusive<T>, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            value.start == other.start && value.end == other.end && value.exhausted == other.exhausted
        }
    }

    /// The derived `Hash`: the start, the end, then whether it is exhausted, as a `bool` hashes.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = RustRangeInclusive<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeInclusive<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
            try Held.hash(value.end, state, hashing)
            try Hashing.writeU8(state, value.exhausted ? 1 : 0)
        }
    }
}

/// `start..end` of integers or `char`s, which is its own iterator: stepping it moves its `start`.
public final class RustRange<Subject: RustStep>: Iter<Subject> {
    public var start: Subject
    public var end: Subject

    public init(_ start: Subject, _ end: Subject) {
        self.start = start
        self.end = end
    }

    override func nextImpl() throws(Panic) -> Subject? {
        guard start < end else { return nil }
        defer { start = Subject.successor(start) }
        return start
    }

    override func nextBackImpl() throws(Panic) -> Subject? {
        guard start < end else { return nil }
        end = Subject.predecessor(end)
        return end
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Subject? {
        if let reached = Subject.forwardChecked(start, index), reached < end {
            start = Subject.successor(reached)
            return reached
        }
        start = end
        return nil
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Subject? {
        if let reached = Subject.backwardChecked(end, index), reached > start {
            end = Subject.predecessor(reached)
            return end
        }
        end = start
        return nil
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        guard start < end else { return (0, 0) }
        guard let steps = Subject.stepsBetween(start, end) else { return (Swift.UInt.max, nil) }
        return (steps, steps)
    }

    override var trustedLenImpl: Swift.Bool { true }
    override var accessImpl: Access { Subject.rangeAccess }
    override var sideEffectsImpl: Swift.Bool { false }

    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Subject {
        Subject.offset(start, index)
    }

    /// What is left of `count` once it has stepped as far as it holds.
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard start < end else { return count }
        let available = Subject.stepsBetween(start, end) ?? Swift.UInt.max
        let taken = Swift.min(available, count)
        start = Subject.forwardChecked(start, taken) ?? end
        return count - taken
    }

    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard start < end else { return count }
        let available = Subject.stepsBetween(start, end) ?? Swift.UInt.max
        let taken = Swift.min(available, count)
        end = Subject.backwardChecked(end, taken) ?? start
        return count - taken
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        guard start < end else { return 0 }
        guard let steps = Subject.stepsBetween(start, end) else {
            try Panics.raise("count overflowed usize", at: StdLocations.current.iterators.rangeCountOverflow)
        }
        return steps
    }

    override func lastImpl() throws(Panic) -> Subject? { try nextBack() }

    public func contains(_ value: Subject) -> Swift.Bool {
        start <= value && value < end
    }

    public var isEmpty: Swift.Bool {
        !(start < end)
    }

    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Subject {
        public typealias Value = RustRange<Subject>

        public static func fmt(_ value: RustRange<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try Element.fmt(value.start, formatter) { return .err(error) }
            if case .err(let error) = try formatter.written(Array("..".utf8)) { return .err(error) }
            return try Element.fmt(value.end, formatter)
        }
    }

    public enum Clone: CloneWitness {
        public typealias Value = RustRange<Subject>

        public static func clone(_ value: RustRange<Subject>, at location: Location) throws(Panic) -> RustRange<Subject> {
            RustRange(value.start, value.end)
        }
    }

    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRange<Subject>
        public typealias Other = RustRange<Subject>

        public static func eq(_ value: RustRange<Subject>, _ other: RustRange<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            value.start == other.start && value.end == other.end
        }
    }

    /// The derived `Hash`: the start, then the end.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Subject {
        public typealias Value = RustRange<Subject>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRange<Subject>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
            try Held.hash(value.end, state, hashing)
        }
    }

    /// The derived `Default`: each end its bound's default, the start first.
    public enum Default<Bound: DefaultWitness>: DefaultWitness where Bound.Value == Subject {
        public typealias Value = RustRange<Subject>

        public static func `default`() throws(Panic) -> RustRange<Subject> {
            let start = try Bound.default()
            return RustRange(start, try Bound.default())
        }
    }
}

/// `start..=end` of integers or `char`s. It steps its ends past each other, and is exhausted once
/// a step overflows, which it keeps beside its ends, as Rust's does.
public final class RustRangeInclusive<Subject: RustStep>: Iter<Subject> {
    public var start: Subject
    public var end: Subject
    var exhausted = false

    public init(_ start: Subject, _ end: Subject) {
        self.start = start
        self.end = end
    }

    override func nextImpl() throws(Panic) -> Subject? {
        guard !isEmpty else { return nil }
        let given = start
        (start, exhausted) = Subject.forwardOverflowing(start, 1)
        return given
    }

    override func nextBackImpl() throws(Panic) -> Subject? {
        guard !isEmpty else { return nil }
        let given = end
        (end, exhausted) = Subject.backwardOverflowing(end, 1)
        return given
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Subject? {
        guard !isEmpty else { return nil }
        let (reached, overflowed) = Subject.forwardOverflowing(start, index)
        let (after, passed) = Subject.forwardOverflowing(reached, 1)
        start = after
        exhausted = overflowed || passed
        return !overflowed && reached <= end ? reached : nil
    }

    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Subject? {
        guard !isEmpty else { return nil }
        let (reached, overflowed) = Subject.backwardOverflowing(end, index)
        let (before, passed) = Subject.backwardOverflowing(reached, 1)
        end = before
        exhausted = overflowed || passed
        return !overflowed && reached >= start ? reached : nil
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        guard !isEmpty else { return (0, 0) }
        guard let steps = Subject.stepsBetween(start, end) else { return (Swift.UInt.max, nil) }
        return (saturatingAdd(steps, 1), checkedAdd(steps, 1))
    }

    override var trustedLenImpl: Swift.Bool { true }

    override func countImpl() throws(Panic) -> Swift.UInt {
        guard !isEmpty else { return 0 }
        guard let steps = Subject.stepsBetween(start, end), let counted = checkedAdd(steps, 1) else {
            try Panics.raise("count overflowed usize", at: StdLocations.current.iterators.rangeCountOverflow)
        }
        return counted
    }

    override func lastImpl() throws(Panic) -> Subject? { try nextBack() }

    /// As Rust's: each item but the last steps its start, and the last exhausts it.
    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Subject) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard !isEmpty else { return .proceed(initial) }
        var accumulated = initial
        while start < end {
            let current = start
            start = Subject.successor(start)
            switch try folder(accumulated, current) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        exhausted = true
        if start == end { return try folder(accumulated, start) }
        return .proceed(accumulated)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Subject) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard !isEmpty else { return .proceed(initial) }
        var accumulated = initial
        while start < end {
            let current = end
            end = Subject.predecessor(end)
            switch try folder(accumulated, current) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        exhausted = true
        if start == end { return try folder(accumulated, start) }
        return .proceed(accumulated)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Subject) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryFold(initial) { (accumulated: Accumulated, item: Subject) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Subject) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try tryRfold(initial) { (accumulated: Accumulated, item: Subject) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    /// Once exhausted it contains nothing, whatever its ends became.
    public func contains(_ value: Subject) -> Swift.Bool {
        !exhausted && start <= value && value <= end
    }

    public var isEmpty: Swift.Bool {
        exhausted || !(start <= end)
    }

    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Subject {
        public typealias Value = RustRangeInclusive<Subject>

        public static func fmt(_ value: RustRangeInclusive<Subject>, _ formatter: Formatter) throws(Panic)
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
        public typealias Value = RustRangeInclusive<Subject>

        public static func clone(_ value: RustRangeInclusive<Subject>, at location: Location) throws(Panic) -> RustRangeInclusive<Subject> {
            let copy = RustRangeInclusive(value.start, value.end)
            copy.exhausted = value.exhausted
            return copy
        }
    }

    /// The derived `PartialEq`: the ends, then whether each is exhausted.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRangeInclusive<Subject>
        public typealias Other = RustRangeInclusive<Subject>

        public static func eq(_ value: RustRangeInclusive<Subject>, _ other: RustRangeInclusive<Subject>, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            value.start == other.start && value.end == other.end && value.exhausted == other.exhausted
        }
    }

    /// The derived `Hash`: the start, the end, then whether it is exhausted, as a `bool` hashes.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Subject {
        public typealias Value = RustRangeInclusive<Subject>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeInclusive<Subject>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
            try Held.hash(value.end, state, hashing)
            try Hashing.writeU8(state, value.exhausted ? 1 : 0)
        }
    }
}

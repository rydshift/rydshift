// `start..end`, `start..=end` and `start..` of values the runtime does not step: no iterators,
// only their ends, which each impl Rust derives asks by the impl of what they are.

/// `start..end` of values the runtime does not step.
public struct ValueRange<Element> {
    public var start: Element
    public var end: Element

    public init(_ start: Element, _ end: Element) {
        self.start = start
        self.end = end
    }

    /// `is_empty`: `!(start < end)`, so a range of ends that do not compare is empty.
    public func isEmpty<Compared: PartialOrdWitness>(_ compared: Compared.Type) throws(Panic) -> Swift.Bool
    where Compared.Value == Element, Compared.Other == Element {
        !(try Compared.lt(start, end, at: StdLocations.current.library.rangeIsEmptyCompare))
    }
}

/// `start..=end` of values the runtime does not step, and whether an iterator exhausted it: one of
/// what the runtime steps, handed to generic code, keeps what stepping it left.
public struct ValueRangeInclusive<Element> {
    public var start: Element
    public var end: Element
    public var exhausted = false

    public init(_ start: Element, _ end: Element) {
        self.start = start
        self.end = end
    }

    /// `is_empty`: `exhausted || !(start <= end)`.
    public func isEmpty<Compared: PartialOrdWitness>(_ compared: Compared.Type) throws(Panic) -> Swift.Bool
    where Compared.Value == Element, Compared.Other == Element {
        if exhausted { return true }
        return !(try Compared.le(
            start, end, at: StdLocations.current.library.rangeInclusiveIsEmptyCompare))
    }
}

/// `start..` of values the runtime does not step.
public struct ValueRangeFrom<Element> {
    public var start: Element

    public init(_ start: Element) {
        self.start = start
    }
}

/// `start` and `end` written through their own `Debug`, with `between` written between them.
func debugEnds<Held: DebugWitness>(
    _ start: Held.Value, _ between: Swift.String, _ end: Held.Value, _ formatter: Formatter, _ held: Held.Type
) throws(Panic) -> FmtResult {
    if case .err(let error) = try Held.fmt(start, formatter) { return .err(error) }
    if case .err(let error) = try formatter.written(Array(between.utf8)) { return .err(error) }
    return try Held.fmt(end, formatter)
}

/// Whether `start` and `end` equal `otherStart` and `otherEnd`, the end asked only of equal starts.
func equalEnds<Held: PartialEqWitness>(
    _ start: Held.Value, _ end: Held.Value, _ otherStart: Held.Other, _ otherEnd: Held.Other,
    _ held: Held.Type, startAt startLocation: Location, endAt endLocation: Location
) throws(Panic) -> Swift.Bool {
    guard try Held.eq(start, otherStart, at: startLocation) else { return false }
    return try Held.eq(end, otherEnd, at: endLocation)
}

extension ValueRange {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = ValueRange<Element>

        public static func fmt(_ value: ValueRange<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugEnds(value.start, "..", value.end, formatter, Held.self)
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = ValueRange<Element>

        public static func clone(_ value: ValueRange<Element>, at location: Location) throws(Panic) -> ValueRange<Element> {
            let start = try Held.clone(
                value.start, at: StdLocations.current.library.rangeCloneStart)
            return ValueRange(
                start, try Held.clone(value.end, at: StdLocations.current.library.rangeCloneEnd))
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = ValueRange<Element>
        public typealias Other = ValueRange<Element>

        public static func eq(_ value: ValueRange<Element>, _ other: ValueRange<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try equalEnds(
                value.start, value.end, other.start, other.end, Held.self,
                startAt: StdLocations.current.library.rangeEqStart,
                endAt: StdLocations.current.library.rangeEqEnd)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = ValueRange<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: ValueRange<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
            try Held.hash(value.end, state, hashing)
        }
    }

    /// The derived `Default`: each end its bound's default, the start first.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Element {
        public typealias Value = ValueRange<Element>

        public static func `default`() throws(Panic) -> ValueRange<Element> {
            let start = try Held.default()
            return ValueRange(start, try Held.default())
        }
    }
}

extension ValueRangeInclusive {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = ValueRangeInclusive<Element>

        public static func fmt(_ value: ValueRangeInclusive<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try debugEnds(value.start, "..=", value.end, formatter, Held.self) {
                return .err(error)
            }
            guard value.exhausted else { return .ok(()) }
            return try formatter.written(Array(" (exhausted)".utf8))
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = ValueRangeInclusive<Element>

        public static func clone(_ value: ValueRangeInclusive<Element>, at location: Location) throws(Panic) -> ValueRangeInclusive<Element> {
            let start = try Held.clone(
                value.start, at: StdLocations.current.library.rangeInclusiveCloneStart)
            var cloned = ValueRangeInclusive(
                start,
                try Held.clone(
                    value.end, at: StdLocations.current.library.rangeInclusiveCloneEnd))
            cloned.exhausted = value.exhausted
            return cloned
        }
    }

    /// The ends, then whether each is exhausted.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = ValueRangeInclusive<Element>
        public typealias Other = ValueRangeInclusive<Element>

        public static func eq(_ value: ValueRangeInclusive<Element>, _ other: ValueRangeInclusive<Element>, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            try equalEnds(
                value.start, value.end, other.start, other.end, Held.self,
                startAt: StdLocations.current.library.rangeInclusiveEqStart,
                endAt: StdLocations.current.library.rangeInclusiveEqEnd)
                && value.exhausted == other.exhausted
        }
    }

    /// The ends, then whether it is exhausted, as a `bool` hashes.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = ValueRangeInclusive<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: ValueRangeInclusive<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
            try Held.hash(value.end, state, hashing)
            try Hashing.writeU8(state, value.exhausted ? 1 : 0)
        }
    }
}

extension ValueRangeFrom {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = ValueRangeFrom<Element>

        public static func fmt(_ value: ValueRangeFrom<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try Held.fmt(value.start, formatter) { return .err(error) }
            return try formatter.written(Array("..".utf8))
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = ValueRangeFrom<Element>

        public static func clone(_ value: ValueRangeFrom<Element>, at location: Location) throws(Panic) -> ValueRangeFrom<Element> {
            ValueRangeFrom(try Held.clone(
                value.start, at: StdLocations.current.library.rangeFromCloneStart))
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = ValueRangeFrom<Element>
        public typealias Other = ValueRangeFrom<Element>

        public static func eq(_ value: ValueRangeFrom<Element>, _ other: ValueRangeFrom<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(
                value.start, other.start, at: StdLocations.current.library.rangeFromEqStart)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = ValueRangeFrom<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: ValueRangeFrom<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
        }
    }
}

// What generic code that holds the ends otherwise is handed or gives back: the range of its ends
// each crossed.

extension ValueRange {
    public func crossed<Crossed, Failure: Swift.Error>(
        _ each: (Element) throws(Failure) -> Crossed
    ) throws(Failure) -> ValueRange<Crossed> {
        ValueRange<Crossed>(try each(start), try each(end))
    }
}

extension ValueRangeInclusive {
    public func crossed<Crossed, Failure: Swift.Error>(
        _ each: (Element) throws(Failure) -> Crossed
    ) throws(Failure) -> ValueRangeInclusive<Crossed> {
        var crossed = ValueRangeInclusive<Crossed>(try each(start), try each(end))
        crossed.exhausted = exhausted
        return crossed
    }
}

extension ValueRangeFrom {
    public func crossed<Crossed, Failure: Swift.Error>(
        _ each: (Element) throws(Failure) -> Crossed
    ) throws(Failure) -> ValueRangeFrom<Crossed> {
        ValueRangeFrom<Crossed>(try each(start))
    }
}

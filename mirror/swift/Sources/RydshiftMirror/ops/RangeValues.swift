// `start..end`, `start..=end` and `start..` of values the runtime does not step: no iterators,
// only their ends, which each impl Rust derives asks by the impl of what they are.

/// `start..end` of values the runtime does not step.
public struct ValueRange<T> {
    public var start: T
    public var end: T

    public init(_ start: T, _ end: T) {
        self.start = start
        self.end = end
    }

    /// `is_empty`: `!(start < end)`, so a range of ends that do not compare is empty.
    public func isEmpty<Compared: PartialOrdWitness>(_ compared: Compared.Type) throws(Panic) -> Swift.Bool
    where Compared.Value == T, Compared.Other == T {
        !(try Compared.lt(start, end))
    }
}

/// `start..=end` of values the runtime does not step, which only an iterator exhausts: never this.
public struct ValueRangeInclusive<T> {
    public var start: T
    public var end: T

    public init(_ start: T, _ end: T) {
        self.start = start
        self.end = end
    }

    /// `is_empty`: `!(start <= end)`.
    public func isEmpty<Compared: PartialOrdWitness>(_ compared: Compared.Type) throws(Panic) -> Swift.Bool
    where Compared.Value == T, Compared.Other == T {
        !(try Compared.le(start, end))
    }
}

/// `start..` of values the runtime does not step.
public struct ValueRangeFrom<T> {
    public var start: T

    public init(_ start: T) {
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
    _ start: Held.Value, _ end: Held.Value, _ otherStart: Held.Other, _ otherEnd: Held.Other, _ held: Held.Type
) throws(Panic) -> Swift.Bool {
    guard try Held.eq(start, otherStart) else { return false }
    return try Held.eq(end, otherEnd)
}

extension ValueRange {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = ValueRange<T>

        public static func fmt(_ value: ValueRange<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugEnds(value.start, "..", value.end, formatter, Held.self)
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = ValueRange<T>

        public static func clone(_ value: ValueRange<T>) throws(Panic) -> ValueRange<T> {
            let start = try Held.clone(value.start)
            return ValueRange(start, try Held.clone(value.end))
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T, Held.Other == T {
        public typealias Value = ValueRange<T>
        public typealias Other = ValueRange<T>

        public static func eq(_ value: ValueRange<T>, _ other: ValueRange<T>) throws(Panic) -> Swift.Bool {
            try equalEnds(value.start, value.end, other.start, other.end, Held.self)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = ValueRange<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: ValueRange<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
            try Held.hash(value.end, state, hashing)
        }
    }

    /// The derived `Default`: each end its bound's default, the start first.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = ValueRange<T>

        public static func `default`() throws(Panic) -> ValueRange<T> {
            let start = try Held.default()
            return ValueRange(start, try Held.default())
        }
    }
}

extension ValueRangeInclusive {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = ValueRangeInclusive<T>

        public static func fmt(_ value: ValueRangeInclusive<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugEnds(value.start, "..=", value.end, formatter, Held.self)
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = ValueRangeInclusive<T>

        public static func clone(_ value: ValueRangeInclusive<T>) throws(Panic) -> ValueRangeInclusive<T> {
            let start = try Held.clone(value.start)
            return ValueRangeInclusive(start, try Held.clone(value.end))
        }
    }

    /// The ends; neither is exhausted.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T, Held.Other == T {
        public typealias Value = ValueRangeInclusive<T>
        public typealias Other = ValueRangeInclusive<T>

        public static func eq(_ value: ValueRangeInclusive<T>, _ other: ValueRangeInclusive<T>) throws(Panic)
            -> Swift.Bool
        {
            try equalEnds(value.start, value.end, other.start, other.end, Held.self)
        }
    }

    /// The ends, then `false`, whether it is exhausted, as a `bool` hashes.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = ValueRangeInclusive<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: ValueRangeInclusive<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
            try Held.hash(value.end, state, hashing)
            try Hashing.writeU8(state, 0)
        }
    }
}

extension ValueRangeFrom {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = ValueRangeFrom<T>

        public static func fmt(_ value: ValueRangeFrom<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try Held.fmt(value.start, formatter) { return .err(error) }
            return try formatter.written(Array("..".utf8))
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = ValueRangeFrom<T>

        public static func clone(_ value: ValueRangeFrom<T>) throws(Panic) -> ValueRangeFrom<T> {
            ValueRangeFrom(try Held.clone(value.start))
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T, Held.Other == T {
        public typealias Value = ValueRangeFrom<T>
        public typealias Other = ValueRangeFrom<T>

        public static func eq(_ value: ValueRangeFrom<T>, _ other: ValueRangeFrom<T>) throws(Panic) -> Swift.Bool {
            try Held.eq(value.start, other.start)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = ValueRangeFrom<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: ValueRangeFrom<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
        }
    }
}

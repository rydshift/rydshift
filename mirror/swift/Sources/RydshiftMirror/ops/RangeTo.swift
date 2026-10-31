// `..end`, `..=end` and `..`: ranges with no start, which are no iterators, and the impls Rust
// derives of each.

/// `..end`.
public struct RustRangeTo<T> {
    public var end: T

    public init(_ end: T) {
        self.end = end
    }
}

/// `..=end`.
public struct RustRangeToInclusive<T> {
    public var end: T

    public init(_ end: T) {
        self.end = end
    }
}

/// `..`, every value.
public struct RustRangeFull {
    public init() {}
}

extension RustRangeTo {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = RustRangeTo<T>

        public static func fmt(_ value: RustRangeTo<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try formatter.written(Array("..".utf8)) { return .err(error) }
            return try Held.fmt(value.end, formatter)
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = RustRangeTo<T>

        public static func clone(_ value: RustRangeTo<T>) throws(Panic) -> RustRangeTo<T> {
            RustRangeTo(try Held.clone(value.end))
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == T {
        public typealias Value = RustRangeTo<T>
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T, Held.Other == T {
        public typealias Value = RustRangeTo<T>
        public typealias Other = RustRangeTo<T>

        public static func eq(_ value: RustRangeTo<T>, _ other: RustRangeTo<T>) throws(Panic) -> Swift.Bool {
            try Held.eq(value.end, other.end)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = RustRangeTo<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeTo<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.end, state, hashing)
        }
    }
}

extension RustRangeToInclusive {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = RustRangeToInclusive<T>

        public static func fmt(_ value: RustRangeToInclusive<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try formatter.written(Array("..=".utf8)) { return .err(error) }
            return try Held.fmt(value.end, formatter)
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = RustRangeToInclusive<T>

        public static func clone(_ value: RustRangeToInclusive<T>) throws(Panic) -> RustRangeToInclusive<T> {
            RustRangeToInclusive(try Held.clone(value.end))
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == T {
        public typealias Value = RustRangeToInclusive<T>
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T, Held.Other == T {
        public typealias Value = RustRangeToInclusive<T>
        public typealias Other = RustRangeToInclusive<T>

        public static func eq(_ value: RustRangeToInclusive<T>, _ other: RustRangeToInclusive<T>) throws(Panic)
            -> Swift.Bool
        {
            try Held.eq(value.end, other.end)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = RustRangeToInclusive<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeToInclusive<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.end, state, hashing)
        }
    }
}

/// `RangeFull` derives each impl of a struct of no fields: one value, which hashes nothing.
extension RustRangeFull {
    public enum Debug: DebugWitness {
        public typealias Value = RustRangeFull

        public static func fmt(_ value: RustRangeFull, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.written(Array("..".utf8))
        }
    }

    public enum Clone: CloneWitness {
        public typealias Value = RustRangeFull

        public static func clone(_ value: RustRangeFull) throws(Panic) -> RustRangeFull { value }
    }

    public enum Copy: CopyWitness {
        public typealias Value = RustRangeFull
    }

    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRangeFull
        public typealias Other = RustRangeFull

        public static func eq(_ value: RustRangeFull, _ other: RustRangeFull) throws(Panic) -> Swift.Bool { true }
    }

    public enum Hash: HashWitness {
        public typealias Value = RustRangeFull

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeFull, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {}
    }

    public enum Default: DefaultWitness {
        public typealias Value = RustRangeFull

        public static func `default`() throws(Panic) -> RustRangeFull { RustRangeFull() }
    }
}

/// What a `drain` names of `length` elements by a range with no start, as `slice::range` reads
/// its bounds.
extension RustRangeTo: SliceBounds where T == Swift.UInt {
    public func positions(_ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Unbounded, .Excluded(end), length)
    }
}

extension RustRangeToInclusive: SliceBounds where T == Swift.UInt {
    public func positions(_ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Unbounded, .Included(end), length)
    }
}

extension RustRangeFull: SliceBounds {
    public func positions(_ length: Swift.Int) throws(Panic) -> Swift.Range<Swift.Int> {
        0..<length
    }
}

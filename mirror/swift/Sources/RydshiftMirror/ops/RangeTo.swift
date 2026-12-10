// `..end`, `..=end` and `..`: ranges with no start, which are no iterators, and the impls Rust
// derives of each.

/// `..end`.
public struct RustRangeTo<Element> {
    public var end: Element

    public init(_ end: Element) {
        self.end = end
    }
}

/// `..=end`.
public struct RustRangeToInclusive<Element> {
    public var end: Element

    public init(_ end: Element) {
        self.end = end
    }
}

/// `..`, every value.
public struct RustRangeFull {
    public init() {}
}

extension RustRangeTo {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = RustRangeTo<Element>

        public static func fmt(_ value: RustRangeTo<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try formatter.written(Array("..".utf8)) { return .err(error) }
            return try Held.fmt(value.end, formatter)
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = RustRangeTo<Element>

        public static func clone(_ value: RustRangeTo<Element>, at location: Location) throws(Panic) -> RustRangeTo<Element> {
            RustRangeTo(try Held.clone(
                value.end, at: StdLocations.current.library.rangeToCloneEnd))
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == Element {
        public typealias Value = RustRangeTo<Element>

        public static func copy(_ value: RustRangeTo<Element>) -> RustRangeTo<Element> {
            RustRangeTo(Held.copy(value.end))
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = RustRangeTo<Element>
        public typealias Other = RustRangeTo<Element>

        public static func eq(_ value: RustRangeTo<Element>, _ other: RustRangeTo<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.end, other.end, at: StdLocations.current.library.rangeToEqEnd)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = RustRangeTo<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeTo<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.end, state, hashing)
        }
    }
}

extension RustRangeToInclusive {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = RustRangeToInclusive<Element>

        public static func fmt(_ value: RustRangeToInclusive<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try formatter.written(Array("..=".utf8)) { return .err(error) }
            return try Held.fmt(value.end, formatter)
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = RustRangeToInclusive<Element>

        public static func clone(_ value: RustRangeToInclusive<Element>, at location: Location) throws(Panic) -> RustRangeToInclusive<Element> {
            RustRangeToInclusive(try Held.clone(
                value.end, at: StdLocations.current.library.rangeToInclusiveCloneEnd))
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == Element {
        public typealias Value = RustRangeToInclusive<Element>

        public static func copy(_ value: RustRangeToInclusive<Element>) -> RustRangeToInclusive<Element> {
            RustRangeToInclusive(Held.copy(value.end))
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = RustRangeToInclusive<Element>
        public typealias Other = RustRangeToInclusive<Element>

        public static func eq(_ value: RustRangeToInclusive<Element>, _ other: RustRangeToInclusive<Element>, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            try Held.eq(
                value.end, other.end,
                at: StdLocations.current.library.rangeToInclusiveEqEnd)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = RustRangeToInclusive<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeToInclusive<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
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

        public static func clone(_ value: RustRangeFull, at location: Location) throws(Panic) -> RustRangeFull { value }
    }

    public enum Copy: CopyWitness {
        public typealias Value = RustRangeFull
    }

    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRangeFull
        public typealias Other = RustRangeFull

        public static func eq(_ value: RustRangeFull, _ other: RustRangeFull, at location: Location) throws(Panic) -> Swift.Bool { true }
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
extension RustRangeTo: SliceBounds where Element == Swift.UInt {
    public func positions(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Unbounded, .Excluded(end), length, at: location)
    }
}

extension RustRangeToInclusive: SliceBounds where Element == Swift.UInt {
    public func positions(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        try SliceRange.bounded(.Unbounded, .Included(end), length, at: location)
    }
}

extension RustRangeFull: SliceBounds {
    public func positions(_ length: Swift.Int, at location: Location) throws(Panic) -> Swift.Range<Swift.Int> {
        0..<length
    }
}

// What generic code that holds the end otherwise is handed or gives back: the range of its end
// crossed.

extension RustRangeTo {
    public func crossed<Crossed, Failure: Swift.Error>(
        _ each: (Element) throws(Failure) -> Crossed
    ) throws(Failure) -> RustRangeTo<Crossed> {
        RustRangeTo<Crossed>(try each(end))
    }
}

extension RustRangeToInclusive {
    public func crossed<Crossed, Failure: Swift.Error>(
        _ each: (Element) throws(Failure) -> Crossed
    ) throws(Failure) -> RustRangeToInclusive<Crossed> {
        RustRangeToInclusive<Crossed>(try each(end))
    }
}

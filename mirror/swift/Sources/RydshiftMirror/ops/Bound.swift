/// `core::ops::Bound`: an end of a range.
public enum Bound<Element> {
    case Included(Element)
    case Excluded(Element)
    case Unbounded

    public var isIncluded: Swift.Bool {
        if case .Included = self { return true }
        return false
    }

    public var isExcluded: Swift.Bool {
        if case .Excluded = self { return true }
        return false
    }

    public var isUnbounded: Swift.Bool {
        if case .Unbounded = self { return true }
        return false
    }

    /// What an `Included` holds, which a pattern reads once it matched one.
    public var includedValue: Element {
        get {
            guard case .Included(let value) = self else {
                fatalError("rydshift: the value of an `Included` read from another bound")
            }
            return value
        }
        set { self = .Included(newValue) }
    }

    /// What an `Excluded` holds, which a pattern reads once it matched one.
    public var excludedValue: Element {
        get {
            guard case .Excluded(let value) = self else {
                fatalError("rydshift: the value of an `Excluded` read from another bound")
            }
            return value
        }
        set { self = .Excluded(newValue) }
    }

    /// `Bound::map`: an unbounded end stays one, and `mapper` is called on what another holds.
    public func map<Output>(_ mapper: (Element) throws(Panic) -> Output) throws(Panic) -> Bound<Output> {
        switch self {
        case .Unbounded: return .Unbounded
        case .Included(let value): return .Included(try mapper(value))
        case .Excluded(let value): return .Excluded(try mapper(value))
        }
    }

    /// The end in a place both sides of a call reach, made again around what it holds as the other
    /// side holds it, each object of the runtime's in it a view (`Placing.swift`).
    public func placed<Output>(_ each: (Element) -> Output) -> Bound<Output> {
        switch self {
        case .Unbounded: return .Unbounded
        case .Included(let value): return .Included(each(value))
        case .Excluded(let value): return .Excluded(each(value))
        }
    }

    /// `Bound<&T>::cloned`: a borrow of a value is the value, so the bound holds a clone of it.
    public func cloned<Cloning: CloneWitness>(_ cloning: Cloning.Type) throws(Panic) -> Bound<Element>
    where Cloning.Value == Element {
        try cloned(cloning, at: StdLocations.current.library.boundClonedValue)
    }

    private func cloned<Cloning: CloneWitness>(
        _ cloning: Cloning.Type, at location: Location
    ) throws(Panic) -> Bound<Element> where Cloning.Value == Element {
        try map { (value: Element) throws(Panic) -> Element in try Cloning.clone(value, at: location) }
    }
}

/// The impls `Bound` derives: `Clone`, `Copy`, `Debug`, `Hash`, `PartialEq` and `Eq`.
extension Bound {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = Bound<Element>

        public static func fmt(_ value: Bound<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Unbounded: return try formatter.writeStr(Str("Unbounded"))
            case .Included(let held): return try field(formatter, Str("Included"), held)
            case .Excluded(let held): return try field(formatter, Str("Excluded"), held)
            }
        }

        static func field(_ formatter: Formatter, _ name: Str, _ held: Element) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, name,
                [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(held, inner) }])
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = Bound<Element>

        public static func clone(_ value: Bound<Element>, at location: Location) throws(Panic) -> Bound<Element> {
            try value.cloned(Held.self, at: StdLocations.current.library.boundCloneValue)
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == Element {
        public typealias Value = Bound<Element>

        public static func copy(_ value: Bound<Element>) -> Bound<Element> {
            switch value {
            case .Included(let held): .Included(Held.copy(held))
            case .Excluded(let held): .Excluded(Held.copy(held))
            case .Unbounded: .Unbounded
            }
        }
    }

    /// The same variant, and what each holds equal by `eq`.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element {
        public typealias Value = Bound<Element>
        public typealias Other = Bound<Held.Other>

        public static func eq(_ value: Bound<Element>, _ other: Bound<Held.Other>, at location: Location) throws(Panic) -> Swift.Bool {
            switch (value, other) {
            case (.Included(let left), .Included(let right)), (.Excluded(let left), .Excluded(let right)):
                return try Held.eq(left, right, at: StdLocations.current.library.boundEqValue)
            case (.Unbounded, .Unbounded): return true
            case (.Included, _), (.Excluded, _), (.Unbounded, _): return false
            }
        }
    }

    /// The discriminant as an `isize`, then what the variant holds.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = Bound<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Bound<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            switch value {
            case .Included(let held):
                try Hashing.writeIsize(state, 0)
                try Held.hash(held, state, hashing)
            case .Excluded(let held):
                try Hashing.writeIsize(state, 1)
                try Held.hash(held, state, hashing)
            case .Unbounded:
                try Hashing.writeIsize(state, 2)
            }
        }
    }
}

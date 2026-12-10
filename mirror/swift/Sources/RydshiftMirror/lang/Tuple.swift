/// A tuple of one field, which Swift has no tuple for.
public struct Tuple1<Element> {
    public var _0: Element

    public init(_ value: Element) {
        _0 = value
    }
}

extension Tuple1 {
    /// `Debug` of a tuple of one field: `(field,)`.
    public enum Debug<Field: DebugWitness>: DebugWitness where Field.Value == Element {
        public typealias Value = Tuple1<Element>

        public static func fmt(_ value: Tuple1<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str(""),
                [DynDebug { (inner: Formatter) throws(Panic) in try Field.fmt(value._0, inner) }])
        }
    }

    public enum Clone<Field: CloneWitness>: CloneWitness where Field.Value == Element {
        public typealias Value = Tuple1<Element>

        public static func clone(_ value: Tuple1<Element>, at location: Location) throws(Panic) -> Tuple1<Element> {
            Tuple1(try Field.clone(value._0, at: StdLocations.current.library.tupleCloneField))
        }
    }

    public enum Default<Field: DefaultWitness>: DefaultWitness where Field.Value == Element {
        public typealias Value = Tuple1<Element>

        public static func `default`() throws(Panic) -> Tuple1<Element> {
            Tuple1(try Field.default())
        }
    }

    public enum Copy<Field: CopyWitness>: CopyWitness where Field.Value == Element {
        public typealias Value = Tuple1<Element>

        public static func copy(_ value: Tuple1<Element>) -> Tuple1<Element> {
            Tuple1(Field.copy(value._0))
        }
    }

    public enum PartialEq<Field: PartialEqWitness>: PartialEqWitness where Field.Value == Element {
        public typealias Value = Tuple1<Element>
        public typealias Other = Tuple1<Field.Other>

        public static func eq(_ value: Tuple1<Element>, _ other: Tuple1<Field.Other>, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            try Field.eq(value._0, other._0, at: StdLocations.current.library.tupleEqField)
        }

        public static func ne(_ value: Tuple1<Element>, _ other: Tuple1<Field.Other>) throws(Panic)
            -> Swift.Bool
        {
            try Field.ne(value._0, other._0)
        }
    }

    public enum PartialOrd<Field: PartialOrdWitness>: PartialOrdWitness where Field.Value == Element {
        public typealias Value = Tuple1<Element>
        public typealias Other = Tuple1<Field.Other>

        public static func partialCmp(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Ordering? {
            try Field.partialCmp(
                value._0, other._0, at: StdLocations.current.library.tuplePartialCmpField)
        }

        public static func lt(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try Field.lt(value._0, other._0, at: StdLocations.current.library.tupleLtLastField)
        }

        public static func le(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try Field.le(value._0, other._0, at: StdLocations.current.library.tupleLeLastField)
        }

        public static func gt(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try Field.gt(value._0, other._0, at: StdLocations.current.library.tupleGtLastField)
        }

        public static func ge(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try Field.ge(value._0, other._0, at: StdLocations.current.library.tupleGeLastField)
        }

        public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Field.chainingLess(value._0, other._0)
        }

        public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Field.chainingGreater(value._0, other._0)
        }
    }

    public enum Ord<Field: OrdWitness>: OrdWitness where Field.Value == Element {
        public typealias Value = Tuple1<Element>
        public typealias Comparing = PartialOrd<Field.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Field.cmp(value._0, other._0)
        }
    }

    public enum Hash<Field: HashWitness>: HashWitness where Field.Value == Element {
        public typealias Value = Tuple1<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Value, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Field.hash(value._0, state, hashing)
        }
    }
}

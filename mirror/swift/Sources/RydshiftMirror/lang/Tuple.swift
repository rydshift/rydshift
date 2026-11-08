/// A tuple of one field, which Swift has no tuple for.
public struct Tuple1<T> {
    public var _0: T

    public init(_ value: T) {
        _0 = value
    }
}

extension Tuple1 {
    /// `Debug` of a tuple of one field: `(field,)`.
    public enum Debug<Field: DebugWitness>: DebugWitness where Field.Value == T {
        public typealias Value = Tuple1<T>

        public static func fmt(_ value: Tuple1<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str(""),
                [DynDebug { (inner: Formatter) throws(Panic) in try Field.fmt(value._0, inner) }])
        }
    }

    public enum Clone<Field: CloneWitness>: CloneWitness where Field.Value == T {
        public typealias Value = Tuple1<T>

        public static func clone(_ value: Tuple1<T>, at location: Location) throws(Panic) -> Tuple1<T> {
            Tuple1(try Field.clone(value._0, at: StdLocations.current.library.tupleCloneField))
        }
    }

    public enum Copy<Field: CopyWitness>: CopyWitness where Field.Value == T {
        public typealias Value = Tuple1<T>

        public static func copy(_ value: Tuple1<T>) -> Tuple1<T> {
            Tuple1(Field.copy(value._0))
        }
    }

    public enum PartialEq<Field: PartialEqWitness>: PartialEqWitness where Field.Value == T {
        public typealias Value = Tuple1<T>
        public typealias Other = Tuple1<Field.Other>

        public static func eq(_ value: Tuple1<T>, _ other: Tuple1<Field.Other>, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            try Field.eq(value._0, other._0, at: StdLocations.current.library.tupleEqField)
        }

        public static func ne(_ value: Tuple1<T>, _ other: Tuple1<Field.Other>) throws(Panic)
            -> Swift.Bool
        {
            try Field.ne(value._0, other._0)
        }
    }
}

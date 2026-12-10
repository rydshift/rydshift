/// `num::TryFromIntError`: a conversion between integer types that the value does not fit.
public struct TryFromIntError: Equatable {
    public let kind: IntErrorKind

    public init(_ kind: IntErrorKind) {
        self.kind = kind
    }

    /// As its derive writes it: a tuple struct of the kind.
    public enum Debug: DebugWitness {
        public typealias Value = TryFromIntError

        public static func fmt(_ value: TryFromIntError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try Formatter.debugTuple(
                formatter, Str("TryFromIntError"),
                [value.kind.debugged])
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryFromIntError

        public static func fmt(_ value: TryFromIntError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            switch value.kind {
            case .empty, .invalidDigit:
                fatalError("rydshift: TryFromIntError holds a parsing-only integer error kind")
            case .posOverflow, .negOverflow, .zero, .notAPowerOfTwo:
                return try formatter.pad(Array(value.kind.message.utf8))
            }
        }
    }

    public typealias Clone = Copied<TryFromIntError>
    public typealias Copy = Copied<TryFromIntError>
    public typealias PartialEq = Primitive<TryFromIntError>
}

extension Integer {
    /// `TryFrom` of another integer type: the value where it fits, and otherwise which end of
    /// this type it passed.
    @inlinable
    public static func tryFrom<Source: BinaryInteger>(_ value: Source) -> RustResult<Number, TryFromIntError> {
        if let converted = Number(exactly: value) { return .ok(converted) }
        return .err(TryFromIntError(value < 0 ? .negOverflow : .posOverflow))
    }
}

/// `num::TryFromIntError`: a conversion between integer types that the value does not fit.
public struct TryFromIntError: Equatable {
    /// `num::IntErrorKind`, of the two a conversion between integers reports.
    public enum Kind: Equatable {
        case posOverflow
        case negOverflow
    }

    public let kind: Kind

    public init(_ kind: Kind) {
        self.kind = kind
    }

    var kindName: StaticString {
        switch kind {
        case .posOverflow: return "PosOverflow"
        case .negOverflow: return "NegOverflow"
        }
    }

    /// As its derive writes it: a tuple struct of the kind.
    public enum Debug: DebugWitness {
        public typealias Value = TryFromIntError

        public static func fmt(_ value: TryFromIntError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try Formatter.debugTuple(
                formatter, Str("TryFromIntError"),
                [
                    DynDebug { (inner: Formatter) throws(Panic) in
                        try inner.writeStr(Str(value.kindName))
                    }
                ])
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryFromIntError

        public static func fmt(_ value: TryFromIntError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            switch value.kind {
            case .posOverflow: return try formatter.pad(Array("number too large to fit in target type".utf8))
            case .negOverflow: return try formatter.pad(Array("number too small to fit in target type".utf8))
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
    public static func tryFrom<Source: BinaryInteger>(_ value: Source) -> RustResult<T, TryFromIntError> {
        if let converted = T(exactly: value) { return .ok(converted) }
        return .err(TryFromIntError(value < 0 ? .negOverflow : .posOverflow))
    }
}

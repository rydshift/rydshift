/// `char::CharTryFromError`: a `u32` that is no `char`.
public struct CharTryFromError: Equatable {
    public init() {}

    /// As its derive writes it: a tuple struct of a unit.
    public enum Debug: DebugWitness {
        public typealias Value = CharTryFromError

        public static func fmt(_ value: CharTryFromError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try Formatter.debugTuple(
                formatter, Str("CharTryFromError"),
                [DynDebug { (inner: Formatter) throws(Panic) in try inner.pad(Array("()".utf8)) }])
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = CharTryFromError

        public static func fmt(_ value: CharTryFromError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array("converted integer out of range for `char`".utf8))
        }
    }

    public typealias Clone = Copied<CharTryFromError>
    public typealias Copy = Copied<CharTryFromError>
    public typealias PartialEq = Primitive<CharTryFromError>
}

extension Char {
    /// `char::try_from(u32)`: the scalar value, where it is one.
    @inlinable
    public static func tryFrom(_ value: UInt32) -> RustResult<Unicode.Scalar, CharTryFromError> {
        guard let scalar = Unicode.Scalar(value) else { return .err(CharTryFromError()) }
        return .ok(scalar)
    }
}

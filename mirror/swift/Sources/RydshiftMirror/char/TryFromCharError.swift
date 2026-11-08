/// `char::TryFromCharError`: a `char` outside an integer type's range.
public struct TryFromCharError: Equatable {
    public init() {}

    public enum Debug: DebugWitness {
        public typealias Value = TryFromCharError

        public static func fmt(_ value: TryFromCharError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try Formatter.debugTuple(
                formatter, Str("TryFromCharError"),
                [DynDebug { (inner: Formatter) throws(Panic) in try inner.pad(Array("()".utf8)) }])
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryFromCharError

        public static func fmt(_ value: TryFromCharError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array("unicode code point out of range".utf8))
        }
    }

    public typealias Clone = Copied<TryFromCharError>
    public typealias Copy = Copied<TryFromCharError>
    public typealias PartialEq = Primitive<TryFromCharError>
}

extension Integer {
    /// `TryFrom<char>` for an integer type.
    @inlinable
    public static func tryFrom(_ value: Unicode.Scalar) -> RustResult<T, TryFromCharError> {
        guard let converted = T(exactly: value.value) else { return .err(TryFromCharError()) }
        return .ok(converted)
    }
}

extension Char {
    /// `u8::try_from(char)`, `u16::try_from(char)` and `usize::try_from(char)`.
    public static func tryIntoInteger<Target: FixedWidthInteger>(
        _ value: Unicode.Scalar
    ) -> RustResult<Target, TryFromCharError> {
        guard let integer = Target(exactly: value.value) else { return .err(TryFromCharError()) }
        return .ok(integer)
    }
}

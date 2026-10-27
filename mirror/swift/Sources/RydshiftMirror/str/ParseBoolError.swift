/// `str::ParseBoolError`: text that is neither `true` nor `false`.
public struct ParseBoolError: Equatable {
    public init() {}

    /// As its derive writes a unit struct: its name.
    public enum Debug: DebugWitness {
        public typealias Value = ParseBoolError

        public static func fmt(_ value: ParseBoolError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.writeStr(Str("ParseBoolError"))
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = ParseBoolError

        public static func fmt(_ value: ParseBoolError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array("provided string was not `true` or `false`".utf8))
        }
    }

    public typealias Clone = Copied<ParseBoolError>
    public typealias PartialEq = Primitive<ParseBoolError>
}

extension Boolean {
    /// `FromStr`: exactly `true` or `false`.
    public static func fromStr(_ text: Str) -> RustResult<Swift.Bool, ParseBoolError> {
        if text == Str("true") { return .ok(true) }
        if text == Str("false") { return .ok(false) }
        return .err(ParseBoolError())
    }
}

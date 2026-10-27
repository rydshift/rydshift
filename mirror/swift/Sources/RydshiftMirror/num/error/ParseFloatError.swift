/// `num::ParseFloatError`: text that is no float.
public struct ParseFloatError: Equatable {
    /// Why: there is no text, or it is not a float's.
    public enum Kind: Equatable {
        case empty
        case invalid
    }

    public let kind: Kind

    public init(_ kind: Kind) {
        self.kind = kind
    }

    /// As its derive writes it: a struct of the kind.
    public enum Debug: DebugWitness {
        public typealias Value = ParseFloatError

        public static func fmt(_ value: ParseFloatError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            let name: StaticString = value.kind == .empty ? "Empty" : "Invalid"
            return try Formatter.debugStruct(
                formatter, Str("ParseFloatError"),
                [(Str("kind"), DynDebug { (inner: Formatter) throws(Panic) in try inner.writeStr(Str(name)) })])
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = ParseFloatError

        public static func fmt(_ value: ParseFloatError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            switch value.kind {
            case .empty: return try formatter.pad(Array("cannot parse float from empty string".utf8))
            case .invalid: return try formatter.pad(Array("invalid float literal".utf8))
            }
        }
    }

    public typealias Clone = Copied<ParseFloatError>
    public typealias PartialEq = Primitive<ParseFloatError>
}

/// `char::ParseCharError`: text that is not one `char`.
public struct ParseCharError: Equatable {
    /// Why: there is none, or more than one.
    public enum Kind: Equatable {
        case emptyString
        case tooManyChars
    }

    public let kind: Kind

    public init(_ kind: Kind) {
        self.kind = kind
    }

    /// As its derive writes it: a struct of the kind.
    public enum Debug: DebugWitness {
        public typealias Value = ParseCharError

        public static func fmt(_ value: ParseCharError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            let name: StaticString = value.kind == .emptyString ? "EmptyString" : "TooManyChars"
            return try Formatter.debugStruct(
                formatter, Str("ParseCharError"),
                [(Str("kind"), DynDebug { (inner: Formatter) throws(Panic) in try inner.writeStr(Str(name)) })])
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = ParseCharError

        public static func fmt(_ value: ParseCharError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            switch value.kind {
            case .emptyString: return try formatter.pad(Array("cannot parse char from empty string".utf8))
            case .tooManyChars: return try formatter.pad(Array("too many characters in string".utf8))
            }
        }
    }

    public typealias Clone = Copied<ParseCharError>
    public typealias PartialEq = Primitive<ParseCharError>
}

extension Char {
    /// `FromStr`: text that is exactly one `char`.
    public static func fromStr(_ text: Str) -> RustResult<Unicode.Scalar, ParseCharError> {
        let scalars = Swift.String(decoding: text.bytes, as: UTF8.self).unicodeScalars
        guard let first = scalars.first else { return .err(ParseCharError(.emptyString)) }
        return scalars.count == 1 ? .ok(first) : .err(ParseCharError(.tooManyChars))
    }
}

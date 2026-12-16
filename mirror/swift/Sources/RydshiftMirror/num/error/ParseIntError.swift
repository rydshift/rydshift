/// `num::ParseIntError`: text that is no integer of the type it is parsed as.
public struct ParseIntError: Equatable {
    public let kind: IntErrorKind

    public init(_ kind: IntErrorKind) {
        self.kind = kind
    }

    /// `ParseIntError::kind`: why the text was no integer, held by the variant's name.
    public static func kindOf(_ error: ParseIntError) -> Swift.String {
        error.kind.name.description
    }

    /// As its derive writes it: a struct of the kind.
    public enum Debug: DebugWitness {
        public typealias Value = ParseIntError

        public static func fmt(_ value: ParseIntError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try Formatter.debugStruct(formatter, Str("ParseIntError"), [(Str("kind"), value.kind.debugged)])
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = ParseIntError

        public static func fmt(_ value: ParseIntError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array(value.kind.message.utf8))
        }
    }

    public typealias Clone = Copied<ParseIntError>
    public typealias PartialEq = Primitive<ParseIntError>
}

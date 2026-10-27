/// `num::IntErrorKind`: why text is no integer, or an integer does not fit another type.
public enum IntErrorKind: Equatable {
    case empty
    case invalidDigit
    case posOverflow
    case negOverflow
    case zero
    case notAPowerOfTwo

    /// The variant's name, as its derived `Debug` writes it.
    var name: StaticString {
        switch self {
        case .empty: return "Empty"
        case .invalidDigit: return "InvalidDigit"
        case .posOverflow: return "PosOverflow"
        case .negOverflow: return "NegOverflow"
        case .zero: return "Zero"
        case .notAPowerOfTwo: return "NotAPowerOfTwo"
        }
    }

    /// What `ParseIntError`'s `Display` writes of it.
    var message: Swift.String {
        switch self {
        case .empty: return "cannot parse integer from empty string"
        case .invalidDigit: return "invalid digit found in string"
        case .posOverflow: return "number too large to fit in target type"
        case .negOverflow: return "number too small to fit in target type"
        case .zero: return "number would be zero for non-zero type"
        case .notAPowerOfTwo: return "number is not a power of two"
        }
    }

    /// The kind as a field its derived `Debug` writes.
    var debugged: DynDebug {
        DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str(name)) }
    }
}

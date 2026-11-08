/// `string::FromUtf8Error`: the bytes a `String` was to be made of, and where they stop being
/// UTF-8.
public struct FromUtf8Error {
    let bytes: Vec<UInt8>
    let error: Utf8Error

    /// `utf8_error`.
    public func utf8Error() -> Utf8Error { error }

    /// `into_bytes`: the bytes, given back.
    public func intoBytes() -> Vec<UInt8> { bytes }

    /// `as_bytes`.
    public func asBytes() -> ArraySlice<UInt8> { bytes.elements[...] }

    /// As its derive writes it: a struct of the bytes and the error.
    public enum Debug: DebugWitness {
        public typealias Value = FromUtf8Error

        public static func fmt(_ value: FromUtf8Error, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("FromUtf8Error"),
                [
                    (Str("bytes"), DynDebug { (inner: Formatter) throws(Panic) in
                        try Vec<UInt8>.Debug<Integer<UInt8>.Debug>.fmt(value.bytes, inner)
                    }),
                    (Str("error"), DynDebug { (inner: Formatter) throws(Panic) in
                        try Utf8Error.Debug.fmt(value.error, inner)
                    }),
                ])
        }
    }

    /// The error's.
    public enum Display: DisplayWitness {
        public typealias Value = FromUtf8Error

        public static func fmt(_ value: FromUtf8Error, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Utf8Error.Display.fmt(value.error, formatter)
        }
    }

    /// A copy of the bytes beside the same error.
    public enum Clone: CloneWitness {
        public typealias Value = FromUtf8Error

        public static func clone(_ value: FromUtf8Error, at location: Location) throws(Panic) -> FromUtf8Error {
            FromUtf8Error(bytes: Vec(elements: value.bytes.elements, growth: .bytes), error: value.error)
        }
    }

    /// The bytes compared, then the errors, as its derive compares them.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = FromUtf8Error
        public typealias Other = FromUtf8Error

        public static func eq(_ value: FromUtf8Error, _ other: FromUtf8Error, at location: Location) throws(Panic) -> Swift.Bool {
            value.bytes.elements == other.bytes.elements && value.error == other.error
        }
    }
}

extension RustString {
    /// `String::from_utf8`: a string of the bytes where they are UTF-8, and otherwise the bytes
    /// given back with where they stop being.
    public static func fromUtf8(_ vector: Vec<UInt8>) -> RustResult<RustString, FromUtf8Error> {
        if let error = Str.utf8Error(vector.elements[...]) {
            return .err(FromUtf8Error(bytes: vector, error: error))
        }
        return .ok(RustString(bytes: vector.elements, cap: vector.cap))
    }

    /// `String::from_utf8_unchecked`, whose caller guarantees valid UTF-8.
    public static func fromUtf8Unchecked(_ vector: Vec<UInt8>) -> RustString {
        RustString(bytes: vector.elements, cap: vector.cap)
    }
}

/// `str::Utf8Error`: where bytes stop being UTF-8, and how many bytes from there are no
/// character, or none where the bytes end inside one.
public struct Utf8Error: Equatable {
    let upTo: Swift.UInt
    let length: UInt8?

    /// `valid_up_to`.
    public func validUpTo() -> Swift.UInt { upTo }

    /// `error_len`.
    public func errorLen() -> Swift.UInt? {
        length.map { (bytes: UInt8) in Swift.UInt(bytes) }
    }

    /// As its derive writes it: a struct of its two fields.
    public enum Debug: DebugWitness {
        public typealias Value = Utf8Error

        public static func fmt(_ value: Utf8Error, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Utf8Error"),
                [
                    (Str("valid_up_to"), DynDebug { (inner: Formatter) throws(Panic) in
                        try Integer<Swift.UInt>.Debug.fmt(value.upTo, inner)
                    }),
                    (Str("error_len"), DynDebug { (inner: Formatter) throws(Panic) in
                        try Option<UInt8>.Debug<Integer<UInt8>.Debug>.fmt(value.length, inner)
                    }),
                ])
        }
    }

    /// Rust's `write!` of the message: each piece and number written in turn, as `write_fmt`
    /// writes them, with none of the formatter's options.
    public enum Display: DisplayWitness {
        public typealias Value = Utf8Error

        public static func fmt(_ value: Utf8Error, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let pieces: [Swift.String]
            if let length = value.length {
                pieces = ["invalid utf-8 sequence of ", "\(length)", " bytes from index ", "\(value.upTo)"]
            } else {
                pieces = ["incomplete utf-8 byte sequence from index ", "\(value.upTo)"]
            }
            for piece in pieces {
                let result = try formatter.written(piece)
                guard case .ok = result else { return result }
            }
            return .ok(())
        }
    }

    public typealias Clone = Copied<Utf8Error>
    public typealias Copy = Copied<Utf8Error>
    public typealias PartialEq = Primitive<Utf8Error>
}

extension Str {
    /// `str::from_utf8`: the bytes as text, where they are UTF-8 as Rust's
    /// `run_utf8_validation` reads it, and otherwise where they stop being.
    public static func fromUtf8(_ bytes: ArraySlice<UInt8>) -> RustResult<Str, Utf8Error> {
        if let error = utf8Error(bytes) { return .err(error) }
        return .ok(Str(bytes: bytes))
    }

    /// `str::from_utf8_unchecked`, whose caller guarantees valid UTF-8.
    public static func fromUtf8Unchecked(_ bytes: ArraySlice<UInt8>) -> Str {
        Str(bytes: bytes)
    }

    /// Where `bytes` stop being UTF-8, or none where they are.
    static func utf8Error(_ bytes: ArraySlice<UInt8>) -> Utf8Error? {
        let start = bytes.startIndex
        let count = bytes.count
        var index = 0
        while index < count {
            let first = bytes[start + index]
            if first < 0x80 {
                index += 1
                continue
            }
            let character = index
            // The byte after the last one read, or none where the bytes end first.
            func next() -> UInt8? {
                index += 1
                return index < count ? bytes[start + index] : nil
            }
            func failed(_ length: UInt8?) -> Utf8Error { Utf8Error(upTo: Swift.UInt(character), length: length) }
            // Whether `byte` is a continuation byte, `10xxxxxx`.
            func continues(_ byte: UInt8) -> Swift.Bool { byte & 0xC0 == 0x80 }
            switch first {
            case 0xC2...0xDF:
                guard let second = next() else { return failed(nil) }
                if !continues(second) { return failed(1) }
            case 0xE0...0xEF:
                guard let second = next() else { return failed(nil) }
                let valid: Swift.Bool
                switch first {
                case 0xE0: valid = (0xA0...0xBF).contains(second)
                case 0xED: valid = (0x80...0x9F).contains(second)
                default: valid = continues(second)
                }
                if !valid { return failed(1) }
                guard let third = next() else { return failed(nil) }
                if !continues(third) { return failed(2) }
            case 0xF0...0xF4:
                guard let second = next() else { return failed(nil) }
                let valid: Swift.Bool
                switch first {
                case 0xF0: valid = (0x90...0xBF).contains(second)
                case 0xF4: valid = (0x80...0x8F).contains(second)
                default: valid = continues(second)
                }
                if !valid { return failed(1) }
                guard let third = next() else { return failed(nil) }
                if !continues(third) { return failed(2) }
                guard let fourth = next() else { return failed(nil) }
                if !continues(fourth) { return failed(3) }
            default:
                return failed(1)
            }
            index += 1
        }
        return nil
    }
}

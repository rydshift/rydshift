/// `char`'s methods. What it is in Unicode is read from the tables generated from Rust's own
/// answers for every code point, so a program reads text as the Rust it was translated from does.
extension Char {
    static func code(_ character: Unicode.Scalar) -> Int32 {
        Int32(bitPattern: character.value)
    }

    public static func isAlphabetic(_ character: Unicode.Scalar) -> Swift.Bool {
        UnicodeTable.contains(UnicodeTables.ALPHABETIC, code(character))
    }

    public static func isNumeric(_ character: Unicode.Scalar) -> Swift.Bool {
        UnicodeTable.contains(UnicodeTables.NUMERIC, code(character))
    }

    public static func isAlphanumeric(_ character: Unicode.Scalar) -> Swift.Bool {
        isAlphabetic(character) || isNumeric(character)
    }

    public static func isUppercase(_ character: Unicode.Scalar) -> Swift.Bool {
        UnicodeTable.contains(UnicodeTables.UPPERCASE, code(character))
    }

    public static func isLowercase(_ character: Unicode.Scalar) -> Swift.Bool {
        UnicodeTable.contains(UnicodeTables.LOWERCASE, code(character))
    }

    public static func isAsciiDigit(_ character: Unicode.Scalar) -> Swift.Bool {
        ("0"..."9").contains(character)
    }

    public static func isAsciiUppercase(_ character: Unicode.Scalar) -> Swift.Bool {
        ("A"..."Z").contains(character)
    }

    public static func isAsciiLowercase(_ character: Unicode.Scalar) -> Swift.Bool {
        ("a"..."z").contains(character)
    }

    public static func isAsciiAlphabetic(_ character: Unicode.Scalar) -> Swift.Bool {
        isAsciiUppercase(character) || isAsciiLowercase(character)
    }

    public static func isAsciiPunctuation(_ character: Unicode.Scalar) -> Swift.Bool {
        ("!"..."/").contains(character) || (":"..."@").contains(character)
            || ("["..."`").contains(character) || ("{"..."~").contains(character)
    }

    /// `to_ascii_lowercase`: an ASCII capital as its small letter, any other as itself.
    static func asciiLowered(_ character: Unicode.Scalar) -> Unicode.Scalar {
        isAsciiUppercase(character) ? Unicode.Scalar(UInt8(character.value) | 0x20) : character
    }

    public static func eqIgnoreAsciiCase(_ character: Unicode.Scalar, _ other: Unicode.Scalar) -> Swift.Bool {
        asciiLowered(character) == asciiLowered(other)
    }

    /// `len_utf8`.
    public static func lenUtf8(_ character: Unicode.Scalar) -> Swift.UInt {
        Swift.UInt(UTF8.width(character))
    }

    /// `encode_utf8`: the character's bytes written at the start of `dst`, and the `&mut str` of
    /// them, which reads them where they are and writes through to them.
    public static func encodeUtf8(_ character: Unicode.Scalar, _ dst: MutSlice<UInt8>) throws(Panic)
        -> MutRef<Str>
    {
        let encoded = Array(Swift.String(Swift.Character(character)).utf8)
        guard dst.count >= encoded.count else {
            let hex = Swift.String(character.value, radix: 16, uppercase: true)
            let code = Swift.String(repeating: "0", count: max(0, 4 - hex.count)) + hex
            try Panics.raise(
                "encode_utf8: need \(encoded.count) bytes to encode U+\(code) but buffer has just \(dst.count)",
                at: StdLocations.current.text.charEncodeUtf8)
        }
        for (position, byte) in encoded.enumerated() { dst[position] = byte }
        let width = encoded.count
        return MutRef(
            get: { Str(bytes: ArraySlice(Array(dst.shared.prefix(width)))) },
            set: { (written: Str) in
                for (position, byte) in written.bytes.enumerated() { dst[position] = byte }
            })
    }

    /// `to_digit`, as Rust computes it: an ASCII letter folded to a capital and counted from
    /// `A`, anything else from `0`, a value past the radix being no digit.
    public static func toDigit(_ character: Unicode.Scalar, _ radix: UInt32) throws(Panic) -> UInt32? {
        guard radix >= 2 && radix <= 36 else {
            try Panics.raise(
                "to_digit: invalid radix -- radix must be in the range 2 to 36 inclusive",
                at: StdLocations.current.text.charToDigitRadix)
        }
        let value = character.value > 0x39 && radix > 10
            ? (character.value &- 0x41) & ~UInt32(0b0010_0000) &+ 10
            : character.value &- 0x30
        return value < radix ? value : nil
    }

    /// `char::from_digit`.
    public static func fromDigit(_ number: UInt32, _ radix: UInt32) throws(Panic) -> Unicode.Scalar? {
        guard radix <= 36 else {
            try Panics.raise(
                "from_digit: radix is too high (maximum 36)",
                at: StdLocations.current.text.charFromDigitRadix)
        }
        guard number < radix else { return nil }
        return Unicode.Scalar(UInt8(number < 10 ? 0x30 + number : 0x61 + number - 10))
    }

    /// What `code` maps to by `runs` (each a first and a last code point, a step and what is
    /// added) or by `expansions` (each a code point, how many it maps to, and them), and
    /// otherwise itself.
    static func mapped(_ runs: [Int32], _ expansions: [Int32], _ character: Unicode.Scalar) -> [Unicode.Scalar] {
        let code = code(character)
        var low = 0
        var high = runs.count / 4 - 1
        while low <= high {
            let middle = (low + high) / 2
            if code < runs[middle * 4] {
                high = middle - 1
            } else if code > runs[middle * 4 + 1] {
                low = middle + 1
            } else {
                // A code point a run of every other one steps over is not mapped by it.
                if (code - runs[middle * 4]) % runs[middle * 4 + 2] == 0 {
                    return [scalar(code + runs[middle * 4 + 3])]
                }
                break
            }
        }
        var position = 0
        while position + 1 < expansions.count {
            let count = Swift.Int(expansions[position + 1])
            if expansions[position] == code {
                return expansions[(position + 2)..<(position + 2 + count)].map(scalar)
            }
            position += 2 + count
        }
        return [character]
    }

    /// The scalar of `code`, which the tables generated from Rust hold only of scalars.
    static func scalar(_ code: Int32) -> Unicode.Scalar {
        Unicode.Scalar(UInt32(bitPattern: code)) ?? "\u{FFFD}"
    }

    /// `to_uppercase`: Rust's `ToUppercase`, an iterator of the one to three `char`s it maps to.
    public static func toUppercase(_ character: Unicode.Scalar) -> Elements<Unicode.Scalar> {
        Elements(mapped(UnicodeTables.TO_UPPERCASE_RUNS, UnicodeTables.TO_UPPERCASE_EXPANSIONS, character), .coercible)
    }

    /// `to_lowercase`: Rust's `ToLowercase`.
    public static func toLowercase(_ character: Unicode.Scalar) -> Elements<Unicode.Scalar> {
        Elements(mapped(UnicodeTables.TO_LOWERCASE_RUNS, UnicodeTables.TO_LOWERCASE_EXPANSIONS, character), .coercible)
    }

    /// `Display` of a `ToUppercase` or a `ToLowercase`: the `char`s it has left, each written as it
    /// is, unpadded.
    public enum CaseMappingDisplay: DisplayWitness {
        public typealias Value = Elements<Unicode.Scalar>

        public static func fmt(_ value: Elements<Unicode.Scalar>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            for character in value.elements[value.front..<value.back] {
                if case .err(let error) = try formatter.writeChar(character) { return .err(error) }
            }
            return .ok(())
        }
    }

    static func debugCaseMapping(
        _ value: Elements<Unicode.Scalar>, _ formatter: Formatter, _ name: Str
    ) throws(Panic) -> FmtResult {
        let remaining = DynDebug { (inner: Formatter) throws(Panic) in
            let list = try inner.debugList()
            for character in value.elements[value.front..<value.back] {
                try list.entry(DynDebug { (field: Formatter) throws(Panic) in
                    try Char.Debug.fmt(character, field)
                })
            }
            return try list.finish()
        }
        let into = DynDebug { (inner: Formatter) throws(Panic) in
            try Formatter.debugTuple(inner, Str("IntoIter"), [remaining])
        }
        let mapping = DynDebug { (inner: Formatter) throws(Panic) in
            try Formatter.debugTuple(inner, Str("CaseMappingIter"), [into])
        }
        return try Formatter.debugTuple(formatter, name, [mapping])
    }

    public enum ToUppercaseDebug: DebugWitness {
        public typealias Value = Elements<Unicode.Scalar>

        public static func fmt(
            _ value: Value, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            try Char.debugCaseMapping(value, formatter, Str("ToUppercase"))
        }
    }

    public enum ToLowercaseDebug: DebugWitness {
        public typealias Value = Elements<Unicode.Scalar>

        public static func fmt(
            _ value: Value, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            try Char.debugCaseMapping(value, formatter, Str("ToLowercase"))
        }
    }
}

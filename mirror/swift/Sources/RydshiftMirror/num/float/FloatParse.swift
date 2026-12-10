/// Text read as a float, as the standard library's `FromStr` reads it.
extension Floating where Number: RustFloat {
    /// An optional sign, then `inf`, `infinity` or `nan` in any case, or decimal digits with an
    /// optional point and exponent: Rust's grammar, which is checked here, since Swift's reads
    /// more. The value is the nearest float to the decimal, which the platform's conversion
    /// rounds to as Rust's does.
    public static func fromStr(_ text: Str) -> RustResult<Number, ParseFloatError> {
        let bytes = text.bytes
        if bytes.isEmpty { return .err(ParseFloatError(.empty)) }
        var rest = bytes
        let negative = rest.first == 0x2D
        if rest.first == 0x2B || rest.first == 0x2D { rest = rest.dropFirst() }
        let lowered = Array(rest.map { (byte: UInt8) in (0x41...0x5A).contains(byte) ? byte | 0x20 : byte })
        if lowered == Array("nan".utf8) {
            return .ok(negative ? Number(bits: Number.nan.bits | (1 << (Number.Bits.bitWidth - 1))) : Number.nan)
        }
        if lowered == Array("inf".utf8) || lowered == Array("infinity".utf8) {
            return .ok(negative ? -Number.infinity : Number.infinity)
        }
        guard decimal(rest), let value = Number(Swift.String(decoding: bytes, as: UTF8.self)) else {
            return .err(ParseFloatError(.invalid))
        }
        return .ok(value)
    }

    /// Whether `bytes` are digits with a point among or around them, at least one digit, and
    /// then an optional exponent: `e` or `E`, an optional sign and at least one digit.
    static func decimal(_ bytes: ArraySlice<UInt8>) -> Swift.Bool {
        let digit = { (byte: UInt8) in (0x30...0x39).contains(byte) }
        var rest = bytes
        let whole = rest.prefix(while: digit).count
        rest = rest.dropFirst(whole)
        var fraction = 0
        if rest.first == 0x2E {
            rest = rest.dropFirst()
            fraction = rest.prefix(while: digit).count
            rest = rest.dropFirst(fraction)
        }
        if whole == 0 && fraction == 0 { return false }
        if rest.first == 0x65 || rest.first == 0x45 {
            rest = rest.dropFirst()
            if rest.first == 0x2B || rest.first == 0x2D { rest = rest.dropFirst() }
            let exponent = rest.prefix(while: digit).count
            if exponent == 0 { return false }
            rest = rest.dropFirst(exponent)
        }
        return rest.isEmpty
    }
}

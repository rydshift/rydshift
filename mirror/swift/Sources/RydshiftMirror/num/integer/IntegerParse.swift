/// Text read as an integer, as the standard library's `from_str_radix` reads it.
extension Integer {
    /// `FromStr`: decimal digits.
    @inlinable
    public static func fromStr(_ text: Str) -> RustResult<Number, ParseIntError> {
        parsed(text.bytes, 10)
    }

    /// An optional sign, then only digits of `radix`, which panics outside two to 36, where
    /// Rust's checks it inside the library.
    @inlinable
    public static func fromStrRadix(_ text: Str, _ radix: UInt32) throws(Panic)
        -> RustResult<Number, ParseIntError>
    {
        if radix < 2 || radix > 36 {
            try Panics.raise(
                "from_ascii_bytes_radix: radix must lie in the range `[2, 36]` - found \(radix)",
                at: IntegerPanicLocations.fromStrRadix(Number.self))
        }
        return parsed(text.bytes, radix)
    }

    /// As Rust's: each digit is read before the product that takes it in is checked, so a
    /// digit that is none is reported before an overflow at the same place.
    @usableFromInline
    static func parsed(_ text: ArraySlice<UInt8>, _ radix: UInt32) -> RustResult<Number, ParseIntError> {
        if text.isEmpty { return .err(ParseIntError(.empty)) }
        if text.count == 1 && (text.first == 0x2B || text.first == 0x2D) {
            return .err(ParseIntError(.invalidDigit))
        }
        var digits = text
        var positive = true
        if digits.first == 0x2B {
            digits = digits.dropFirst()
        } else if digits.first == 0x2D && Number.isSigned {
            digits = digits.dropFirst()
            positive = false
        }
        let base = Number(radix)
        var result: Number = 0
        for byte in digits {
            let product = result.multipliedReportingOverflow(by: base)
            guard let digit = digitValue(byte, radix) else { return .err(ParseIntError(.invalidDigit)) }
            if product.overflow {
                return .err(ParseIntError(positive ? .posOverflow : .negOverflow))
            }
            let (next, overflow) =
                positive
                ? product.partialValue.addingReportingOverflow(Number(digit))
                : product.partialValue.subtractingReportingOverflow(Number(digit))
            if overflow { return .err(ParseIntError(positive ? .posOverflow : .negOverflow)) }
            result = next
        }
        return .ok(result)
    }

    /// `char::to_digit` of the byte read as a `char`.
    @usableFromInline
    static func digitValue(_ byte: UInt8, _ radix: UInt32) -> UInt32? {
        let scalar = UInt32(byte)
        let value = byte > 0x39 && radix > 10 ? ((scalar &- 0x41) & ~0b0010_0000) + 10 : scalar &- 0x30
        return value < radix ? value : nil
    }
}

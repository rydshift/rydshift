/// `char`'s ASCII classes and conversions, and its UTF-16 width.
extension Char {
    /// `char::from_u32`: the scalar value, where `value` is one.
    public static func fromU32(_ value: UInt32) -> Unicode.Scalar? {
        Unicode.Scalar(value)
    }

    /// `from_u32_unchecked`, defined only for a `value` that is a `char`, which it gives.
    public static func fromU32Unchecked(_ value: UInt32) -> Unicode.Scalar {
        Unicode.Scalar(value) ?? "\u{FFFD}"
    }

    /// `len_utf16`.
    public static func lenUtf16(_ character: Unicode.Scalar) -> Swift.UInt {
        character.value < 0x10000 ? 1 : 2
    }

    /// `is_control`: Unicode's general category `Cc`.
    public static func isControl(_ character: Unicode.Scalar) -> Swift.Bool {
        character.value <= 0x1F || (0x7F...0x9F).contains(character.value)
    }

    /// `is_digit`: whether `to_digit` gives a digit, which panics as it does.
    public static func isDigit(_ character: Unicode.Scalar, _ radix: UInt32) throws(Panic) -> Swift.Bool {
        try toDigit(character, radix) != nil
    }

    public static func isAscii(_ character: Unicode.Scalar) -> Swift.Bool {
        character.value < 0x80
    }

    public static func isAsciiAlphanumeric(_ character: Unicode.Scalar) -> Swift.Bool {
        isAsciiAlphabetic(character) || isAsciiDigit(character)
    }

    public static func isAsciiOctdigit(_ character: Unicode.Scalar) -> Swift.Bool {
        ("0"..."7").contains(character)
    }

    public static func isAsciiHexdigit(_ character: Unicode.Scalar) -> Swift.Bool {
        isAsciiDigit(character) || ("a"..."f").contains(character) || ("A"..."F").contains(character)
    }

    public static func isAsciiGraphic(_ character: Unicode.Scalar) -> Swift.Bool {
        ("!"..."~").contains(character)
    }

    public static func isAsciiWhitespace(_ character: Unicode.Scalar) -> Swift.Bool {
        switch character {
        case "\t", "\n", "\u{0C}", "\r", " ": return true
        default: return false
        }
    }

    public static func isAsciiControl(_ character: Unicode.Scalar) -> Swift.Bool {
        character.value <= 0x1F || character.value == 0x7F
    }

    public static func toAsciiUppercase(_ character: Unicode.Scalar) -> Unicode.Scalar {
        isAsciiLowercase(character) ? Unicode.Scalar(UInt8(character.value) & ~0x20) : character
    }

    public static func toAsciiLowercase(_ character: Unicode.Scalar) -> Unicode.Scalar {
        asciiLowered(character)
    }
}

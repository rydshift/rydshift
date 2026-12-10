/// The methods of `u8` that read a byte as ASCII, as the standard library classifies it.
extension Integer where Number == UInt8 {
    @inlinable
    public static func isAscii(_ byte: UInt8) -> Swift.Bool { byte < 0x80 }

    @inlinable
    public static func isAsciiUppercase(_ byte: UInt8) -> Swift.Bool { (0x41...0x5A).contains(byte) }

    @inlinable
    public static func isAsciiLowercase(_ byte: UInt8) -> Swift.Bool { (0x61...0x7A).contains(byte) }

    @inlinable
    public static func isAsciiDigit(_ byte: UInt8) -> Swift.Bool { (0x30...0x39).contains(byte) }

    @inlinable
    public static func isAsciiOctdigit(_ byte: UInt8) -> Swift.Bool { (0x30...0x37).contains(byte) }

    @inlinable
    public static func isAsciiAlphabetic(_ byte: UInt8) -> Swift.Bool {
        isAsciiUppercase(byte) || isAsciiLowercase(byte)
    }

    @inlinable
    public static func isAsciiAlphanumeric(_ byte: UInt8) -> Swift.Bool {
        isAsciiAlphabetic(byte) || isAsciiDigit(byte)
    }

    @inlinable
    public static func isAsciiHexdigit(_ byte: UInt8) -> Swift.Bool {
        isAsciiDigit(byte) || (0x41...0x46).contains(byte) || (0x61...0x66).contains(byte)
    }

    @inlinable
    public static func isAsciiControl(_ byte: UInt8) -> Swift.Bool { byte < 0x20 || byte == 0x7F }

    @inlinable
    public static func isAsciiGraphic(_ byte: UInt8) -> Swift.Bool { (0x21...0x7E).contains(byte) }

    @inlinable
    public static func isAsciiPunctuation(_ byte: UInt8) -> Swift.Bool {
        (0x21...0x2F).contains(byte) || (0x3A...0x40).contains(byte)
            || (0x5B...0x60).contains(byte) || (0x7B...0x7E).contains(byte)
    }

    /// A tab, a line feed, a form feed, a carriage return or a space: not a vertical tab.
    @inlinable
    public static func isAsciiWhitespace(_ byte: UInt8) -> Swift.Bool {
        byte == 0x09 || byte == 0x0A || byte == 0x0C || byte == 0x0D || byte == 0x20
    }

    @inlinable
    public static func toAsciiLowercase(_ byte: UInt8) -> UInt8 {
        isAsciiUppercase(byte) ? byte | 0x20 : byte
    }

    @inlinable
    public static func toAsciiUppercase(_ byte: UInt8) -> UInt8 {
        isAsciiLowercase(byte) ? byte & ~0x20 : byte
    }

    @inlinable
    public static func eqIgnoreAsciiCase(_ byte: UInt8, _ other: UInt8) -> Swift.Bool {
        toAsciiLowercase(byte) == toAsciiLowercase(other)
    }
}

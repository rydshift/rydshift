/// `&str`: UTF-8 text the program borrows, which Rust keeps from changing while it does. Two
/// are equal when their bytes are, as Rust compares them.
public struct Str: Equatable {
    public let bytes: ArraySlice<UInt8>

    public init(bytes: ArraySlice<UInt8>) {
        self.bytes = bytes
    }

    /// A string literal.
    public init(_ literal: StaticString) {
        bytes = literal.withUTF8Buffer { buffer in Array(buffer)[...] }
    }

    public enum Display {
        public static func fmt(_ value: Str, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Array(value.bytes))
        }
    }

    public enum Debug {
        /// Between double quotes, each character as `char`'s `Debug` escapes it, but for a
        /// single quote, which needs none there.
        public static func fmt(_ value: Str, _ formatter: Formatter) throws(Panic) -> FmtResult {
            var escaped: [UInt8] = [0x22]
            for character in Swift.String(decoding: value.bytes, as: UTF8.self).unicodeScalars {
                escaped.append(contentsOf: Char.escapedDebug(character, quote: "\""))
            }
            escaped.append(0x22)
            return try formatter.written(escaped)
        }
    }
}

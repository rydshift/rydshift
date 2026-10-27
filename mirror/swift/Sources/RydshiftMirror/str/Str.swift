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

    public enum Display: DisplayWitness {
        public typealias Value = Str

        public static func fmt(_ value: Str, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Array(value.bytes))
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Str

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

extension Str {
    /// Whether `bytes` occur in the text.
    func has(_ bytes: [UInt8]) -> Swift.Bool {
        if bytes.isEmpty { return true }
        guard bytes.count <= self.bytes.count else { return false }
        var start = self.bytes.startIndex
        while start <= self.bytes.endIndex - bytes.count {
            if self.bytes[start..<(start + bytes.count)].elementsEqual(bytes) { return true }
            start += 1
        }
        return false
    }

    public func contains(_ pattern: Str) -> Swift.Bool {
        has(Array(pattern.bytes))
    }

    public func contains(_ pattern: Unicode.Scalar) -> Swift.Bool {
        has(Char.utf8(pattern))
    }

    public func startsWith(_ pattern: Str) -> Swift.Bool {
        bytes.starts(with: pattern.bytes)
    }

    public func startsWith(_ pattern: Unicode.Scalar) -> Swift.Bool {
        bytes.starts(with: Char.utf8(pattern))
    }

    public func endsWith(_ pattern: Str) -> Swift.Bool {
        bytes.reversed().starts(with: pattern.bytes.reversed())
    }

    public func endsWith(_ pattern: Unicode.Scalar) -> Swift.Bool {
        bytes.reversed().starts(with: Char.utf8(pattern).reversed())
    }

    /// The text after `prefix`, where it starts with it.
    func stripped(prefix: [UInt8]) -> Str? {
        bytes.starts(with: prefix) ? Str(bytes: bytes.dropFirst(prefix.count)) : nil
    }

    /// The text before `suffix`, where it ends with it.
    func stripped(suffix: [UInt8]) -> Str? {
        bytes.reversed().starts(with: suffix.reversed()) ? Str(bytes: bytes.dropLast(suffix.count)) : nil
    }

    public func stripPrefix(_ pattern: Str) -> Str? { stripped(prefix: Array(pattern.bytes)) }
    public func stripPrefix(_ pattern: Unicode.Scalar) -> Str? { stripped(prefix: Char.utf8(pattern)) }
    public func stripSuffix(_ pattern: Str) -> Str? { stripped(suffix: Array(pattern.bytes)) }
    public func stripSuffix(_ pattern: Unicode.Scalar) -> Str? { stripped(suffix: Char.utf8(pattern)) }

    /// `is_char_boundary`: whether `index` is where a `char` starts, or the end.
    public func isCharBoundary(_ index: Swift.UInt) -> Swift.Bool {
        if index == 0 { return true }
        guard index < Swift.UInt(bytes.count) else { return index == Swift.UInt(bytes.count) }
        // A byte that continues a `char` is `0b10xx_xxxx`.
        return bytes[bytes.startIndex + Swift.Int(index)] & 0xC0 != 0x80
    }

    /// The characters of the text, with where each starts.
    var scalars: [(Swift.Int, Unicode.Scalar)] {
        var found: [(Swift.Int, Unicode.Scalar)] = []
        var position = bytes.startIndex
        for scalar in Swift.String(decoding: bytes, as: UTF8.self).unicodeScalars {
            found.append((position, scalar))
            position += Char.utf8(scalar).count
        }
        return found
    }

    /// `trim`: without the whitespace, as `char::is_whitespace` says, at either end.
    public func trim() -> Str {
        trimStart().trimEnd()
    }

    public func trimStart() -> Str {
        let first = scalars.first { entry in !Char.isWhitespace(entry.1) }
        return Str(bytes: bytes[(first?.0 ?? bytes.endIndex)...])
    }

    public func trimEnd() -> Str {
        guard let last = scalars.last(where: { entry in !Char.isWhitespace(entry.1) }) else {
            return Str(bytes: bytes[bytes.startIndex..<bytes.startIndex])
        }
        return Str(bytes: bytes[..<(last.0 + Char.utf8(last.1).count)])
    }
}

extension Str {
    /// `len`: how many bytes.
    public var len: Swift.UInt {
        Swift.UInt(bytes.count)
    }

    public var isEmpty: Swift.Bool {
        bytes.isEmpty
    }
}

/// Text orders by its bytes, as Rust's `str` does.
extension Str: Comparable {
    public static func < (left: Str, right: Str) -> Swift.Bool {
        left.bytes.lexicographicallyPrecedes(right.bytes)
    }

    public typealias PartialOrd = Ordered<Str>
    public typealias Ord = Ordered<Str>
}

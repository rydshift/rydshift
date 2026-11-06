/// The case of text, mapped `char` by `char` as Rust's `str` maps it.
extension Str {
    /// Each `char` of the text, in order.
    var characters: [Unicode.Scalar] {
        scalars.map { (entry: (Swift.Int, Unicode.Scalar)) in entry.1 }
    }

    /// The text of `characters`, the case of this text, as Rust's `to_lowercase` and
    /// `to_uppercase` make it: a buffer as long as this text, holding its ASCII prefix converted,
    /// and each `char` after it pushed.
    func cased(_ characters: [Unicode.Scalar]) throws(Panic) -> RustString {
        let prefix = bytes.prefix { (byte: UInt8) in byte <= 127 }.count
        let result = RustString(
            bytes: characters.prefix(prefix).flatMap(Char.utf8), cap: Swift.UInt(bytes.count))
        for character in characters.dropFirst(prefix) { try result.push(character) }
        return result
    }

    /// `str::to_uppercase`.
    public func toUppercase() throws(Panic) -> RustString {
        try cased(characters.flatMap { (character: Unicode.Scalar) in
            Char.mapped(UnicodeTables.TO_UPPERCASE_RUNS, UnicodeTables.TO_UPPERCASE_EXPANSIONS, character)
        })
    }

    /// `str::to_lowercase`: a capital sigma lowercases to a final sigma where it ends a word, as
    /// Rust decides that.
    public func toLowercase() throws(Panic) -> RustString {
        let characters = characters
        var lowered: [Unicode.Scalar] = []
        lowered.reserveCapacity(characters.count)
        for (index, character) in characters.enumerated() {
            guard character == "\u{3A3}" else {
                lowered.append(contentsOf: Char.mapped(
                    UnicodeTables.TO_LOWERCASE_RUNS, UnicodeTables.TO_LOWERCASE_EXPANSIONS, character))
                continue
            }
            let final = Str.casedAfterIgnorable(characters[..<index].reversed())
                && !Str.casedAfterIgnorable(characters[(index + 1)...])
            lowered.append(final ? "\u{3C2}" : "\u{3C3}")
        }
        return try cased(lowered)
    }

    /// Whether, past the `char`s the final sigma's rule skips, the next of `characters` is cased.
    static func casedAfterIgnorable<Characters: Sequence>(_ characters: Characters) -> Swift.Bool
    where Characters.Element == Unicode.Scalar {
        for character in characters {
            if UnicodeTable.contains(UnicodeTables.CASE_IGNORABLE, Char.code(character)) { continue }
            return UnicodeTable.contains(UnicodeTables.CASED, Char.code(character))
        }
        return false
    }

    /// `str::to_ascii_uppercase`: the text made a string of its own, then changed in place.
    public func toAsciiUppercase() -> RustString {
        RustString(
            bytes: bytes.map { (byte: UInt8) in (0x61...0x7A).contains(byte) ? byte & ~0x20 : byte },
            cap: Swift.UInt(bytes.count))
    }

    /// `str::to_ascii_lowercase`.
    public func toAsciiLowercase() -> RustString {
        RustString(
            bytes: bytes.map { (byte: UInt8) in (0x41...0x5A).contains(byte) ? byte | 0x20 : byte },
            cap: Swift.UInt(bytes.count))
    }
}

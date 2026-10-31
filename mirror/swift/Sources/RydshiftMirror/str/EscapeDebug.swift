extension Str {
    /// `str::escape_debug`: `flat_map` of each character's `char::escape_debug`, which escapes
    /// both quotes.
    public func escapeDebug() -> FlattenIter<Unicode.Scalar, Unicode.Scalar> {
        FlattenIter(
            Chars(self),
            { (character: Unicode.Scalar) throws(Panic) -> Iter<Unicode.Scalar> in
                Elements(Str.escapedDebug(character), .sequential)
            },
            .many)
    }

    /// `char::escape_debug` of `character`, as the characters it writes.
    static func escapedDebug(_ character: Unicode.Scalar) -> [Unicode.Scalar] {
        let bytes: [UInt8] = character == "\"" ? [0x5C, 0x22] : Char.escapedDebug(character, quote: "'")
        return Swift.Array(Swift.String(decoding: bytes, as: UTF8.self).unicodeScalars)
    }
}

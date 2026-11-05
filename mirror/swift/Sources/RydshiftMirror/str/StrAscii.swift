extension Str {
    /// `split_ascii_whitespace`: the pieces between runs of ASCII whitespace, none empty.
    public func splitAsciiWhitespace() -> SplitWhitespace {
        SplitWhitespace(split(.predicate({ (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
            Char.isAsciiWhitespace(character)
        })))
    }

    /// `trim_ascii`: without the ASCII whitespace at either end.
    public func trimAscii() -> Str {
        trimAsciiStart().trimAsciiEnd()
    }

    /// `trim_ascii_start`: without the ASCII whitespace it starts with.
    public func trimAsciiStart() -> Str {
        Str(bytes: bytes.drop(while: { (byte: UInt8) in Char.isAsciiWhitespace(Unicode.Scalar(byte)) }))
    }

    /// `trim_ascii_end`: without the ASCII whitespace it ends with.
    public func trimAsciiEnd() -> Str {
        var end = bytes.endIndex
        while end > bytes.startIndex, Char.isAsciiWhitespace(Unicode.Scalar(bytes[end - 1])) {
            end -= 1
        }
        return Str(bytes: bytes[bytes.startIndex..<end])
    }

    /// `floor_char_boundary`: the closest boundary of a `char` at or before `index`, the length
    /// past the end.
    public func floorCharBoundary(_ index: Swift.UInt) -> Swift.UInt {
        guard index < Swift.UInt(bytes.count) else { return Swift.UInt(bytes.count) }
        var found = index
        while !isCharBoundary(found) { found -= 1 }
        return found
    }

    /// `ceil_char_boundary`: the closest boundary of a `char` at or after `index`, the length
    /// past the end.
    public func ceilCharBoundary(_ index: Swift.UInt) -> Swift.UInt {
        guard index < Swift.UInt(bytes.count) else { return Swift.UInt(bytes.count) }
        var found = index
        while !isCharBoundary(found) { found += 1 }
        return found
    }
}

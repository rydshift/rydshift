/// Text searched by a pattern, as Rust's `Pattern` impls search it: a `char` and text by their
/// UTF-8 bytes, which match only where a `char` starts, and a closure by each `char` the search
/// hands it, from the end the search starts at.
extension Str {
    /// Where the first occurrence of `needle` starts, the start for no bytes.
    func firstStart(of needle: ArraySlice<UInt8>) -> Swift.UInt? {
        guard needle.count <= bytes.count else { return nil }
        let base = bytes.startIndex
        for start in 0...(bytes.count - needle.count)
        where bytes[(base + start)..<(base + start + needle.count)].elementsEqual(needle) {
            return Swift.UInt(start)
        }
        return nil
    }

    /// Where the last occurrence of `needle` starts, the end for no bytes.
    func lastStart(of needle: ArraySlice<UInt8>) -> Swift.UInt? {
        guard needle.count <= bytes.count else { return nil }
        let base = bytes.startIndex
        for start in stride(from: bytes.count - needle.count, through: 0, by: -1)
        where bytes[(base + start)..<(base + start + needle.count)].elementsEqual(needle) {
            return Swift.UInt(start)
        }
        return nil
    }

    /// `str::find` of a `char`: where its first occurrence starts.
    public func find(_ pattern: Unicode.Scalar) -> Swift.UInt? {
        firstStart(of: Char.utf8(pattern)[...])
    }

    /// `str::find` of text: where its first occurrence starts, the start for empty text.
    public func find(_ pattern: Str) -> Swift.UInt? {
        firstStart(of: pattern.bytes)
    }

    /// `str::find` of a closure: where the first `char` it holds of starts, each handed to it
    /// from the front, as `MultiCharEqSearcher::next` hands them.
    public func find(_ pattern: (Unicode.Scalar) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        let indices = CharIndices(self)
        while let entry = try indices.next() {
            if try pattern(entry.1) { return entry.0 }
        }
        return nil
    }

    /// `str::find` of a character set: where the first character in the set starts.
    public func find(_ pattern: ArraySlice<Unicode.Scalar>) throws(Panic) -> Swift.UInt? {
        try find { (character: Unicode.Scalar) in pattern.contains(character) }
    }

    /// `str::rfind` of a `char`: where its last occurrence starts, as `CharSearcher` finds the
    /// last byte of its UTF-8 from the back and compares the rest.
    public func rfind(_ pattern: Unicode.Scalar) -> Swift.UInt? {
        lastStart(of: Char.utf8(pattern)[...])
    }

    /// `str::rfind` of text: where its last occurrence starts, as `StrSearcher`'s
    /// `next_match_back` finds it, the end for empty text.
    public func rfind(_ pattern: Str) -> Swift.UInt? {
        lastStart(of: pattern.bytes)
    }

    /// `str::rfind` of a closure: where the last `char` it holds of starts, each handed to it
    /// from the back, as `MultiCharEqSearcher::next_back` hands them.
    public func rfind(_ pattern: (Unicode.Scalar) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        let indices = CharIndices(self)
        while let entry = try indices.nextBack() {
            if try pattern(entry.1) { return entry.0 }
        }
        return nil
    }

    /// `str::rfind` of a character set: where the last character in the set starts.
    public func rfind(_ pattern: ArraySlice<Unicode.Scalar>) throws(Panic) -> Swift.UInt? {
        try rfind { (character: Unicode.Scalar) in pattern.contains(character) }
    }

    /// `str::contains` of a closure: whether it holds of a `char`, each handed to it from the
    /// front until one it holds of.
    public func contains(_ pattern: (Unicode.Scalar) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        try find(pattern) != nil
    }

    public func contains(_ pattern: ArraySlice<Unicode.Scalar>) throws(Panic) -> Swift.Bool {
        try find(pattern) != nil
    }

    /// `str::starts_with` of a closure: whether it holds of the first `char`, the only one the
    /// search's first step hands it.
    public func startsWith(_ pattern: (Unicode.Scalar) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard let first = try Chars(self).next() else { return false }
        return try pattern(first)
    }

    public func startsWith(_ pattern: ArraySlice<Unicode.Scalar>) throws(Panic) -> Swift.Bool {
        try startsWith { (character: Unicode.Scalar) in pattern.contains(character) }
    }

    /// `str::ends_with` of a closure: whether it holds of the last `char`.
    public func endsWith(_ pattern: (Unicode.Scalar) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard let last = try Chars(self).nextBack() else { return false }
        return try pattern(last)
    }

    public func endsWith(_ pattern: ArraySlice<Unicode.Scalar>) throws(Panic) -> Swift.Bool {
        try endsWith { (character: Unicode.Scalar) in pattern.contains(character) }
    }

    /// `str::strip_prefix` of a closure: the text after the first `char`, where it holds of it.
    public func stripPrefix(_ pattern: (Unicode.Scalar) throws(Panic) -> Swift.Bool) throws(Panic) -> Str? {
        guard let first = try Chars(self).next(), try pattern(first) else { return nil }
        return Str(bytes: bytes.dropFirst(Char.utf8(first).count))
    }

    public func stripPrefix(_ pattern: ArraySlice<Unicode.Scalar>) throws(Panic) -> Str? {
        try stripPrefix { (character: Unicode.Scalar) in pattern.contains(character) }
    }

    /// `str::strip_suffix` of a closure: the text before the last `char`, where it holds of it.
    public func stripSuffix(_ pattern: (Unicode.Scalar) throws(Panic) -> Swift.Bool) throws(Panic) -> Str? {
        guard let last = try Chars(self).nextBack(), try pattern(last) else { return nil }
        return Str(bytes: bytes.dropLast(Char.utf8(last).count))
    }

    public func stripSuffix(_ pattern: ArraySlice<Unicode.Scalar>) throws(Panic) -> Str? {
        try stripSuffix { (character: Unicode.Scalar) in pattern.contains(character) }
    }
}

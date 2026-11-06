/// `str`'s methods of a pattern: the splits, which search only as they are stepped, and what
/// searches at once, each step of the search Rust's.
extension Str {
    func pieces(_ pattern: StrPattern, _ trailing: TrailingPiece) -> SplitPieces {
        SplitPieces(pattern.searcher(self), trailing)
    }

    public func split(_ pattern: StrPattern) -> StrSplit {
        StrSplit(pieces(pattern, .kept), from: .front, .separated, limit: nil)
    }

    public func rsplit(_ pattern: StrPattern) -> StrSplit {
        StrSplit(pieces(pattern, .kept), from: .back, .separated, limit: nil)
    }

    public func splitTerminator(_ pattern: StrPattern) -> StrSplit {
        StrSplit(pieces(pattern, .dropped), from: .front, .separated, limit: nil)
    }

    public func rsplitTerminator(_ pattern: StrPattern) -> StrSplit {
        StrSplit(pieces(pattern, .dropped), from: .back, .separated, limit: nil)
    }

    public func splitInclusive(_ pattern: StrPattern) -> StrSplit {
        StrSplit(pieces(pattern, .dropped), from: .front, .inclusive, limit: nil)
    }

    public func splitn(_ count: Swift.UInt, _ pattern: StrPattern) -> StrSplit {
        StrSplit(pieces(pattern, .kept), from: .front, .separated, limit: count)
    }

    public func rsplitn(_ count: Swift.UInt, _ pattern: StrPattern) -> StrSplit {
        StrSplit(pieces(pattern, .kept), from: .back, .separated, limit: count)
    }

    /// `split_whitespace`: a split at `char::is_whitespace`, its empty pieces passed over.
    public func splitWhitespace() -> SplitWhitespace {
        SplitWhitespace(split(.predicate({ (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
            Char.isWhitespace(character)
        })))
    }

    public func matches(_ pattern: StrPattern) -> StrMatches {
        StrMatches(pattern.searcher(self), from: .front)
    }

    public func rmatches(_ pattern: StrPattern) -> StrMatches {
        StrMatches(pattern.searcher(self), from: .back)
    }

    public func matchIndices(_ pattern: StrPattern) -> StrMatchIndices {
        StrMatchIndices(matches(pattern))
    }

    public func rmatchIndices(_ pattern: StrPattern) -> StrMatchIndices {
        StrMatchIndices(rmatches(pattern))
    }

    /// The text before and after the first match.
    public func splitOnce(_ pattern: StrPattern) throws(Panic) -> (Str, Str)? {
        let searcher = pattern.searcher(self)
        guard let found = try searcher.nextMatch() else { return nil }
        return (searcher.piece(0, found.0), searcher.piece(found.1, bytes.count))
    }

    /// The text before and after the last match.
    public func rsplitOnce(_ pattern: StrPattern) throws(Panic) -> (Str, Str)? {
        let searcher = pattern.searcher(self)
        guard let found = try searcher.nextMatchBack() else { return nil }
        return (searcher.piece(0, found.0), searcher.piece(found.1, bytes.count))
    }

    /// `replace`: each match from the front, `replacement` in its place.
    public func replace(_ pattern: StrPattern, _ replacement: Str) throws(Panic) -> RustString {
        try replaced(pattern, replacement, limit: nil)
    }

    /// `replacen`: the first `count` matches replaced, the search going no further, as Rust's
    /// `take(count)` of its `match_indices`.
    public func replacen(_ pattern: StrPattern, _ replacement: Str, _ count: Swift.UInt) throws(Panic)
        -> RustString
    {
        try replaced(pattern, replacement, limit: count)
    }

    /// Rust's: `replace` of one ASCII byte by another maps the bytes, in a buffer as long as the
    /// text; any other `replace` starts from the text's length where what it finds is no longer
    /// than its replacement, and from nothing otherwise, and `replacen` from 32; each piece is then
    /// pushed, growing the string as a push does.
    func replaced(_ pattern: StrPattern, _ replacement: Str, limit: Swift.UInt?) throws(Panic)
        -> RustString
    {
        if limit == nil, let from = pattern.asciiByte, replacement.bytes.count == 1,
            let to = replacement.bytes.first
        {
            let mapped = bytes.map { (byte: UInt8) in byte == from ? to : byte }
            return RustString(bytes: mapped, cap: Swift.UInt(mapped.count))
        }
        let fits = pattern.utf8Length.map { (length: Swift.Int) in length <= replacement.bytes.count }
        let result = RustString(
            bytes: [], cap: limit != nil ? 32 : fits == true ? Swift.UInt(bytes.count) : 0)
        let searcher = pattern.searcher(self)
        var lastEnd = 0
        var left = limit
        while left != 0 {
            left = left.map { (count: Swift.UInt) in count - 1 }
            guard let found = try searcher.nextMatch() else { break }
            try result.pushStr(searcher.piece(lastEnd, found.0))
            try result.pushStr(replacement)
            lastEnd = found.1
        }
        try result.pushStr(searcher.piece(lastEnd, bytes.count))
        return result
    }

    /// `trim_matches`: from the first `char` the pattern rejects from the front to the end of the
    /// last it rejects from the back, both ends one search's.
    public func trimMatches(_ pattern: StrPattern) throws(Panic) -> Str {
        let searcher = pattern.searcher(self)
        var start = 0
        var end = 0
        if let rejected = try searcher.nextReject() {
            start = rejected.0
            end = rejected.1
        }
        if let rejected = try searcher.nextRejectBack() {
            end = rejected.1
        }
        return searcher.piece(start, end)
    }

    public func trimStartMatches(_ pattern: StrPattern) throws(Panic) -> Str {
        let searcher = pattern.searcher(self)
        let start = try searcher.nextReject()?.0 ?? bytes.count
        return searcher.piece(start, bytes.count)
    }

    public func trimEndMatches(_ pattern: StrPattern) throws(Panic) -> Str {
        let searcher = pattern.searcher(self)
        let end = try searcher.nextRejectBack()?.1 ?? 0
        return searcher.piece(0, end)
    }
}

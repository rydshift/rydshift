/// Which end of the text a search steps from.
enum SearchEnd {
    case front
    case back

    var opposite: SearchEnd {
        switch self {
        case .front: return .back
        case .back: return .front
        }
    }
}

/// What a piece of a split holds of the match that ends it: nothing, or all of it.
enum Piecing {
    case separated
    case inclusive
}

/// Whether a split gives the empty piece after a last match that ends the text.
enum TrailingPiece {
    case kept
    case dropped
}

/// `SplitInternal`: the pieces of the haystack between what its searcher matches, from either end.
final class SplitPieces {
    var start = 0
    var end: Swift.Int
    let matcher: any Searcher
    var allowTrailingEmpty: Swift.Bool
    var finished = false
    /// Whether the split was made to give a last empty piece, which names its Rust type.
    let trailing: TrailingPiece

    init(_ matcher: any Searcher, _ trailing: TrailingPiece) {
        self.matcher = matcher
        self.trailing = trailing
        end = matcher.haystack.bytes.count
        switch trailing {
        case .kept: allowTrailingEmpty = true
        case .dropped: allowTrailingEmpty = false
        }
    }

    /// A clone's, as `SplitInternal` derives it: where `original` is, with a clone of its searcher.
    init(as original: SplitPieces) throws(Panic) {
        start = original.start
        end = original.end
        matcher = try original.matcher.clone()
        trailing = original.trailing
        allowTrailingEmpty = original.allowTrailingEmpty
        finished = original.finished
    }

    func getEnd() -> Str? {
        guard !finished else { return nil }
        finished = true
        guard allowTrailingEmpty || end - start > 0 else { return nil }
        return matcher.piece(start, end)
    }

    func next(_ piecing: Piecing) throws(Panic) -> Str? {
        guard !finished else { return nil }
        guard let found = try matcher.nextMatch() else { return getEnd() }
        let piece: Str
        switch piecing {
        case .separated: piece = matcher.piece(start, found.0)
        case .inclusive: piece = matcher.piece(start, found.1)
        }
        start = found.1
        return piece
    }

    func nextBack(_ piecing: Piecing) throws(Panic) -> Str? {
        guard !finished else { return nil }
        if !allowTrailingEmpty {
            allowTrailingEmpty = true
            if let piece = try nextBack(piecing), !piece.isEmpty { return piece }
            if finished { return nil }
        }
        guard let found = try matcher.nextMatchBack() else {
            finished = true
            return matcher.piece(start, end)
        }
        let piece = matcher.piece(found.1, end)
        switch piecing {
        case .separated: end = found.0
        case .inclusive: end = found.1
        }
        return piece
    }
}

/// `str::split` and its kin (`Split`, `RSplit`, `SplitTerminator`, `RSplitTerminator`,
/// `SplitInclusive`, `SplitN`, `RSplitN`): the pieces, from the end the method names, of no more
/// than `limit` where it has one. Rust's own methods are `Iterator`'s defaults.
public final class StrSplit: Iter<Str> {
    let pieces: SplitPieces
    let from: SearchEnd
    let piecing: Piecing
    var limit: Swift.UInt?

    init(_ pieces: SplitPieces, from: SearchEnd, _ piecing: Piecing, limit: Swift.UInt?) {
        self.pieces = pieces
        self.from = from
        self.piecing = piecing
        self.limit = limit
    }

    func step(_ end: SearchEnd) throws(Panic) -> Str? {
        switch end {
        case .front: return try pieces.next(piecing)
        case .back: return try pieces.nextBack(piecing)
        }
    }

    /// `SplitNInternal::next` where it has a limit: the last piece is the rest of the text.
    override func nextImpl() throws(Panic) -> Str? {
        if let limit {
            switch limit {
            case 0: return nil
            case 1:
                self.limit = 0
                return pieces.getEnd()
            default:
                self.limit = limit - 1
            }
        }
        return try step(from)
    }

    override func nextBackImpl() throws(Panic) -> Str? {
        try step(from.opposite)
    }

    /// The drop: the closure its pattern is, where that owns a value with a destructor.
    override func dropImpl() throws(Panic) {
        try dropClosure()
        try pieces.matcher.dropPattern()
    }

    /// `Clone` of a split, which its pattern's searcher being `Clone` makes it: where it is, with
    /// a clone of its searcher.
    public enum Clone: CloneWitness {
        public typealias Value = StrSplit

        public static func clone(_ value: StrSplit, at location: Location) throws(Panic) -> StrSplit {
            try value.cloned()
        }
    }

    /// A clone: where the split is, with a clone of its searcher, which clones the closure it owns.
    func cloned() throws(Panic) -> StrSplit {
        StrSplit(try SplitPieces(as: pieces), from: from, piecing, limit: limit).dropsAs(self)
    }
}

/// `SplitWhitespace`: the pieces of a split at each `char` that is whitespace, but the empty ones.
public final class SplitWhitespace: Iter<Str> {
    let split: StrSplit

    init(_ split: StrSplit) {
        self.split = split
    }

    override func nextImpl() throws(Panic) -> Str? {
        while let piece = try split.next() {
            if !piece.isEmpty { return piece }
        }
        return nil
    }

    override func nextBackImpl() throws(Panic) -> Str? {
        while let piece = try split.nextBack() {
            if !piece.isEmpty { return piece }
        }
        return nil
    }

    override func lastImpl() throws(Panic) -> Str? {
        try nextBack()
    }

    /// `SplitWhitespace` derives `Clone`: a clone of the split it filters.
    public enum Clone: CloneWitness {
        public typealias Value = SplitWhitespace

        public static func clone(
            _ value: SplitWhitespace, at location: Location
        ) throws(Panic) -> SplitWhitespace {
            SplitWhitespace(try value.split.cloned()).dropsAs(value)
        }
    }
}

/// `Matches` and `RMatches`: the text of each match, from the end the method names.
public final class StrMatches: Iter<Str> {
    let matcher: any Searcher
    let from: SearchEnd

    init(_ matcher: any Searcher, from: SearchEnd) {
        self.matcher = matcher
        self.from = from
    }

    func step(_ end: SearchEnd) throws(Panic) -> Str? {
        let found: (Swift.Int, Swift.Int)?
        switch end {
        case .front: found = try matcher.nextMatch()
        case .back: found = try matcher.nextMatchBack()
        }
        return found.map { (bounds: (Swift.Int, Swift.Int)) in matcher.piece(bounds.0, bounds.1) }
    }

    override func nextImpl() throws(Panic) -> Str? { try step(from) }
    override func nextBackImpl() throws(Panic) -> Str? { try step(from.opposite) }

    /// The drop: the closure its pattern is, where that owns a value with a destructor.
    override func dropImpl() throws(Panic) {
        try dropClosure()
        try matcher.dropPattern()
    }

    public enum Clone: CloneWitness {
        public typealias Value = StrMatches

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            StrMatches(try value.matcher.clone(), from: value.from).dropsAs(value)
        }
    }
}

/// `MatchIndices` and `RMatchIndices`: where each match starts, and its text.
public final class StrMatchIndices: Iter<(Swift.UInt, Str)> {
    let matches: StrMatches

    init(_ matches: StrMatches) {
        self.matches = matches
    }

    func located(_ piece: Str?) -> (Swift.UInt, Str)? {
        piece.map { (found: Str) in
            (Swift.UInt(found.bytes.startIndex - matches.matcher.haystack.bytes.startIndex), found)
        }
    }

    override func nextImpl() throws(Panic) -> (Swift.UInt, Str)? { located(try matches.next()) }
    override func nextBackImpl() throws(Panic) -> (Swift.UInt, Str)? { located(try matches.nextBack()) }

    /// The drop: the closure its pattern is, where that owns a value with a destructor.
    override func dropImpl() throws(Panic) {
        try dropClosure()
        try matches.matcher.dropPattern()
    }

    public enum Clone: CloneWitness {
        public typealias Value = StrMatchIndices

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            let matches = try StrMatches.Clone.clone(value.matches, at: location)
            return StrMatchIndices(matches).dropsAs(value)
        }
    }
}

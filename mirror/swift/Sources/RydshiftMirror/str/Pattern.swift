/// What text is searched by, as Rust's `Pattern` impls: a `char`, any of several `char`s, text, or
/// a closure handed each `char` the search reaches, which a clone of its searcher shares, or, where
/// the closure's clone copies what it holds, owns and clones.
public enum StrPattern {
    case char(Unicode.Scalar)
    case chars(ArraySlice<Unicode.Scalar>)
    case text(Str)
    case predicate((Unicode.Scalar) throws(Panic) -> Swift.Bool)
    /// A closure whose clone copies what it holds: the searcher owns it, a clone of the searcher a
    /// clone of it, and the iterator that steps the search drops it.
    case owned(Owning<Unicode.Scalar, Swift.Bool>)

    /// The length of what `Pattern::as_utf8_pattern` gives: a `char`'s UTF-8 or the text; nothing
    /// for any other pattern.
    var utf8Length: Swift.Int? {
        switch self {
        case .char(let needle): Char.utf8(needle).count
        case .text(let needle): needle.bytes.count
        case .chars, .predicate, .owned: nil
        }
    }

    /// The one ASCII byte `replace`'s fast path swaps: one byte of text, or an ASCII `char`.
    var asciiByte: UInt8? {
        switch self {
        case .char(let needle): needle.isASCII ? UInt8(truncatingIfNeeded: needle.value) : nil
        case .text(let needle): needle.bytes.count == 1 ? needle.bytes.first : nil
        case .chars, .predicate, .owned: nil
        }
    }

    /// `Pattern::into_searcher`: nothing is asked of the pattern until the search steps.
    func searcher(_ haystack: Str) -> any Searcher {
        switch self {
        case .char(let needle):
            return CharwiseSearcher(haystack) { (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
                character == needle
            }
        case .chars(let needles):
            return CharwiseSearcher(haystack) { (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
                needles.contains(character)
            }
        case .text(let needle):
            return TextSearcher(haystack, needle)
        case .predicate(let predicate):
            return CharwiseSearcher(haystack, predicate)
        case .owned(let owner):
            return CharwiseSearcher(haystack, owner: owner)
        }
    }
}

/// `SearchStep`: where a step of a search matched, or passed over text that does not, by byte
/// offsets from the start of the haystack.
enum SearchStep {
    case match(Swift.Int, Swift.Int)
    case reject(Swift.Int, Swift.Int)
    case done
}

/// `Searcher` and `ReverseSearcher`: steps through a haystack from its front and from its back,
/// each end where the other's steps left it for a searcher that is double-ended. Each searcher
/// derives `Clone`: a clone searches on from where it is.
protocol Searcher: AnyObject {
    var haystack: Str { get }
    func next() throws(Panic) -> SearchStep
    func nextBack() throws(Panic) -> SearchStep
    func clone() throws(Panic) -> any Searcher
    /// Drops the closure it owns, where it owns one.
    func dropPattern() throws(Panic)
}

extension Searcher {
    func nextMatch() throws(Panic) -> (Swift.Int, Swift.Int)? {
        while true {
            switch try next() {
            case .match(let start, let end): return (start, end)
            case .reject: continue
            case .done: return nil
            }
        }
    }

    func nextReject() throws(Panic) -> (Swift.Int, Swift.Int)? {
        while true {
            switch try next() {
            case .reject(let start, let end): return (start, end)
            case .match: continue
            case .done: return nil
            }
        }
    }

    func nextMatchBack() throws(Panic) -> (Swift.Int, Swift.Int)? {
        while true {
            switch try nextBack() {
            case .match(let start, let end): return (start, end)
            case .reject: continue
            case .done: return nil
            }
        }
    }

    func nextRejectBack() throws(Panic) -> (Swift.Int, Swift.Int)? {
        while true {
            switch try nextBack() {
            case .reject(let start, let end): return (start, end)
            case .match: continue
            case .done: return nil
            }
        }
    }

    /// The text between two byte offsets of the haystack.
    func piece(_ start: Swift.Int, _ end: Swift.Int) -> Str {
        haystack.between(Swift.UInt(start), Swift.UInt(end))
    }
}

/// `CharSearcher` and `MultiCharEqSearcher`: one `char` a step, from the front or the back of what
/// neither end has passed, each handed to `matches` once, as the step reaches it.
final class CharwiseSearcher: Searcher {
    let haystack: Str
    let indices: CharIndices
    let matches: (Unicode.Scalar) throws(Panic) -> Swift.Bool
    /// The closure it owns, which its clone clones.
    let owner: Owning<Unicode.Scalar, Swift.Bool>?

    init(_ haystack: Str, _ matches: @escaping (Unicode.Scalar) throws(Panic) -> Swift.Bool) {
        self.haystack = haystack
        indices = CharIndices(haystack)
        self.matches = matches
        owner = nil
    }

    init(_ haystack: Str, owner: Owning<Unicode.Scalar, Swift.Bool>) {
        self.haystack = haystack
        indices = CharIndices(haystack)
        matches = owner.function
        self.owner = owner
    }

    /// A clone's: as far from each end as `original`, matching by what it matches by, or by
    /// `owner`, the clone of the closure it owns.
    init(as original: CharwiseSearcher, owner: Owning<Unicode.Scalar, Swift.Bool>?) {
        haystack = original.haystack
        indices = CharIndices(as: original.indices)
        matches = owner?.function ?? original.matches
        self.owner = owner
    }

    func clone() throws(Panic) -> any Searcher {
        CharwiseSearcher(as: self, owner: try owner?.cloned())
    }

    func dropPattern() throws(Panic) {
        try owner?.drop()
    }

    func step(_ entry: (Swift.UInt, Unicode.Scalar)?) throws(Panic) -> SearchStep {
        guard let entry else { return .done }
        let from = Swift.Int(entry.0)
        let to = from + Char.utf8(entry.1).count
        return try matches(entry.1) ? .match(from, to) : .reject(from, to)
    }

    func next() throws(Panic) -> SearchStep {
        try step(try indices.next())
    }

    func nextBack() throws(Panic) -> SearchStep {
        try step(try indices.nextBack())
    }
}

/// `StrSearcher`: text by its bytes, each match where the needle's bytes are, the first from the
/// front not overlapping the last, as the two-way search finds them; a step that does not match
/// passes over one `char`. An empty needle matches between every two `char`s, and at either end.
final class TextSearcher: Searcher {
    let haystack: Str
    let needle: ArraySlice<UInt8>
    var position = 0
    var end: Swift.Int
    var matchesForward = true
    var matchesBackward = true
    var finished = false

    init(_ haystack: Str, _ needle: Str) {
        self.haystack = haystack
        self.needle = needle.bytes
        end = haystack.bytes.count
    }

    /// A clone's: as far from each end as `original`.
    init(as original: TextSearcher) {
        haystack = original.haystack
        needle = original.needle
        position = original.position
        end = original.end
        matchesForward = original.matchesForward
        matchesBackward = original.matchesBackward
        finished = original.finished
    }

    func clone() throws(Panic) -> any Searcher {
        TextSearcher(as: self)
    }

    func dropPattern() throws(Panic) {}

    var length: Swift.Int { haystack.bytes.count }

    /// Whether the needle's bytes are the haystack's from `start`.
    func found(at start: Swift.Int) -> Swift.Bool {
        guard start >= 0, start + needle.count <= length else { return false }
        let base = haystack.bytes.startIndex + start
        return haystack.bytes[base..<(base + needle.count)].elementsEqual(needle)
    }

    func boundary(_ offset: Swift.Int) -> Swift.Bool {
        haystack.isCharBoundary(Swift.UInt(offset))
    }

    func next() throws(Panic) -> SearchStep {
        if needle.isEmpty {
            if finished { return .done }
            let matching = matchesForward
            matchesForward.toggle()
            let start = position
            if matching { return .match(start, start) }
            guard start < length else {
                finished = true
                return .done
            }
            position += Chars.width(haystack.bytes[haystack.bytes.startIndex + start])
            return .reject(start, position)
        }
        if position == length { return .done }
        let start = position
        if found(at: start) {
            position += needle.count
            return .match(start, position)
        }
        position += 1
        while !boundary(position) { position += 1 }
        return .reject(start, position)
    }

    func nextBack() throws(Panic) -> SearchStep {
        if needle.isEmpty {
            if finished { return .done }
            let matching = matchesBackward
            matchesBackward.toggle()
            let stop = end
            if matching { return .match(stop, stop) }
            guard stop > 0 else {
                finished = true
                return .done
            }
            end -= 1
            while !boundary(end) { end -= 1 }
            return .reject(end, stop)
        }
        if end == 0 { return .done }
        let stop = end
        if found(at: stop - needle.count) {
            end -= needle.count
            return .match(end, stop)
        }
        end -= 1
        while !boundary(end) { end -= 1 }
        return .reject(end, stop)
    }
}

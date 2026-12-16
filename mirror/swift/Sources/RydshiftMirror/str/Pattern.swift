/// What text is searched by, as Rust's `Pattern` impls: a `char`, any of several `char`s, text, or
/// a closure handed each `char` the search reaches, which a clone of its searcher shares, or, where
/// the closure's clone copies what it holds, owns and clones.
public enum StrPattern {
    case char(Unicode.Scalar)
    /// Any of several `char`s: an array, a borrow of one, or a slice, which their searchers'
    /// `Debug` names.
    case chars(ArraySlice<Unicode.Scalar>, CharsPattern)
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

    /// A closure that tracks its caller, handed the line of `MultiCharEq::matches`, from which
    /// Rust's searcher calls it, or the locations the library is known to hand it.
    public static func tracked(
        _ predicate: @escaping (Unicode.Scalar, Location, Location) throws(Panic) -> Swift.Bool,
        _ caller: Location = StdLocations.current.iterators.strPatternPredicateCalled,
        _ traitCaller: Location = StdLocations.current.library.fnMutCallMut
    ) -> StrPattern {
        .predicate { (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
            try predicate(character, caller, traitCaller)
        }
    }

    /// `Pattern::into_searcher`: nothing is asked of the pattern until the search steps.
    func searcher(_ haystack: Str) -> any Searcher {
        switch self {
        case .char(let needle):
            return CharSearcher(haystack, needle)
        case .chars(let needles, let form):
            let held = Swift.Array(needles)
            let kind: ManyChars =
                switch form {
                case .array: .array(held)
                case .arrayRef: .arrayRef(held)
                case .slice: .slice(held)
                }
            return MultiCharEqSearcher(haystack, kind) { (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
                needles.contains(character)
            }
        case .text(let needle):
            return StrSearcher(haystack, needle)
        case .predicate(let predicate):
            return MultiCharEqSearcher(haystack, .predicate, predicate)
        case .owned(let owner):
            return MultiCharEqSearcher(haystack, owner: owner)
        }
    }
}

/// Which of Rust's patterns of several `char`s a `chars` pattern is.
public enum CharsPattern {
    case array
    case arrayRef
    case slice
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
    /// The next match or reject from either end, which a searcher finds faster where it can, as
    /// Rust's overrides the defaults of its `Searcher`.
    func nextMatch() throws(Panic) -> (Swift.Int, Swift.Int)?
    func nextReject() throws(Panic) -> (Swift.Int, Swift.Int)?
    func nextMatchBack() throws(Panic) -> (Swift.Int, Swift.Int)?
    func nextRejectBack() throws(Panic) -> (Swift.Int, Swift.Int)?
    func clone() throws(Panic) -> any Searcher
    /// Drops the closure it owns, where it owns one.
    func dropPattern() throws(Panic)
    /// Its `Debug`, as Rust's type of it writes it.
    func debug(_ formatter: Formatter) throws(Panic) -> FmtResult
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

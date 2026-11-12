/// The searchers of Rust's `Pattern` impls, as `core::str::pattern` writes them: each steps its
/// haystack as Rust's does and keeps what Rust's keeps, which its `Debug` writes.

/// `CharSearcher`: a `char`, found by the last byte of its UTF-8 from either end, as `memchr` finds
/// it, and stepped one `char` at a time where a search steps.
final class CharSearcher: Searcher {
    let haystack: Str
    var finger: Swift.Int
    var fingerBack: Swift.Int
    let needle: Unicode.Scalar
    let encoded: [UInt8]

    init(_ haystack: Str, _ needle: Unicode.Scalar) {
        self.haystack = haystack
        finger = 0
        fingerBack = haystack.bytes.count
        self.needle = needle
        encoded = Char.utf8(needle)
    }

    /// A clone's: where `original` is.
    init(as original: CharSearcher) {
        haystack = original.haystack
        finger = original.finger
        fingerBack = original.fingerBack
        needle = original.needle
        encoded = original.encoded
    }

    func clone() throws(Panic) -> any Searcher { CharSearcher(as: self) }
    func dropPattern() throws(Panic) {}

    func byte(_ offset: Swift.Int) -> UInt8 { haystack.bytes[haystack.bytes.startIndex + offset] }

    /// Whether the needle's UTF-8 is the haystack's from `start`.
    func encodedAt(_ start: Swift.Int) -> Swift.Bool {
        guard start >= 0, start + encoded.count <= haystack.bytes.count else { return false }
        return (0..<encoded.count).allSatisfy { (offset: Swift.Int) in byte(start + offset) == encoded[offset] }
    }

    func next() throws(Panic) -> SearchStep {
        let oldFinger = finger
        guard oldFinger < fingerBack else { return .done }
        let start = haystack.bytes.startIndex + oldFinger
        let width = Chars.width(haystack.bytes[start])
        let character = Chars.scalar(haystack.bytes, start, width)
        finger += width
        return character == needle ? .match(oldFinger, finger) : .reject(oldFinger, finger)
    }

    func nextBack() throws(Panic) -> SearchStep {
        let oldFinger = fingerBack
        guard finger < oldFinger else { return .done }
        var start = oldFinger - 1
        while !haystack.isCharBoundary(Swift.UInt(start)) { start -= 1 }
        let character = Chars.scalar(haystack.bytes, haystack.bytes.startIndex + start, oldFinger - start)
        fingerBack = start
        return character == needle ? .match(fingerBack, oldFinger) : .reject(fingerBack, oldFinger)
    }

    func nextMatch() throws(Panic) -> (Swift.Int, Swift.Int)? {
        guard let last = encoded.last else { return nil }
        while true {
            guard finger <= fingerBack else { return nil }
            guard let index = (finger..<fingerBack).first(where: { (offset: Swift.Int) in byte(offset) == last }) else {
                finger = fingerBack
                return nil
            }
            finger = index + 1
            if finger >= encoded.count {
                let found = finger - encoded.count
                if encodedAt(found) { return (found, finger) }
            }
        }
    }

    func nextMatchBack() throws(Panic) -> (Swift.Int, Swift.Int)? {
        guard let last = encoded.last else { return nil }
        while true {
            guard finger <= fingerBack else { return nil }
            guard let index = (finger..<fingerBack).last(where: { (offset: Swift.Int) in byte(offset) == last }) else {
                fingerBack = finger
                return nil
            }
            let shift = encoded.count - 1
            if index >= shift {
                let found = index - shift
                if encodedAt(found) {
                    fingerBack = found
                    return (fingerBack, fingerBack + encoded.count)
                }
            }
            fingerBack = index
        }
    }

    func debug(_ formatter: Formatter) throws(Panic) -> FmtResult {
        let utf8Encoded = encoded + Swift.Array(repeating: 0, count: 4 - encoded.count)
        return try Formatter.debugStruct(
            formatter, Str("CharSearcher"),
            [
                (Str("haystack"), debugValue(haystack, Str.Debug.self)),
                (Str("finger"), debugValue(Swift.UInt(finger), Integer<Swift.UInt>.Debug.self)),
                (Str("finger_back"), debugValue(Swift.UInt(fingerBack), Integer<Swift.UInt>.Debug.self)),
                (Str("needle"), debugValue(needle, Char.Debug.self)),
                (Str("utf8_size"), debugValue(UInt8(encoded.count), Integer<UInt8>.Debug.self)),
                (Str("utf8_encoded"), debugValue(utf8Encoded[...], Slices<UInt8>.Debug<Integer<UInt8>.Debug>.self)),
            ])
    }
}

/// Which of Rust's types searches by several `char`s, which their `Debug` names.
enum ManyChars {
    case array([Unicode.Scalar])
    case arrayRef([Unicode.Scalar])
    case slice([Unicode.Scalar])
    case predicate
}

/// `MultiCharEqSearcher`, through `CharArraySearcher`, `CharArrayRefSearcher`, `CharSliceSearcher`
/// and `CharPredicateSearcher`: one `char` a step, from the front or the back of what neither end
/// has passed, each handed to `matches` once, as the step reaches it.
final class MultiCharEqSearcher: Searcher {
    let haystack: Str
    let indices: CharIndices
    let matches: (Unicode.Scalar) throws(Panic) -> Swift.Bool
    let kind: ManyChars
    /// The closure it owns, which its clone clones.
    let owner: Owning<Unicode.Scalar, Swift.Bool>?

    init(
        _ haystack: Str, _ kind: ManyChars,
        _ matches: @escaping (Unicode.Scalar) throws(Panic) -> Swift.Bool
    ) {
        self.haystack = haystack
        indices = CharIndices(haystack)
        self.matches = matches
        self.kind = kind
        owner = nil
    }

    init(_ haystack: Str, owner: Owning<Unicode.Scalar, Swift.Bool>) {
        self.haystack = haystack
        indices = CharIndices(haystack)
        matches = owner.function
        kind = .predicate
        self.owner = owner
    }

    /// A clone's: as far from each end as `original`, matching by what it matches by, or by
    /// `owner`, the clone of the closure it owns.
    init(as original: MultiCharEqSearcher, owner: Owning<Unicode.Scalar, Swift.Bool>?) {
        haystack = original.haystack
        indices = CharIndices(as: original.indices)
        matches = owner?.function ?? original.matches
        kind = original.kind
        self.owner = owner
    }

    func clone() throws(Panic) -> any Searcher {
        MultiCharEqSearcher(as: self, owner: try owner?.cloned())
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

    func next() throws(Panic) -> SearchStep { try step(try indices.next()) }
    func nextBack() throws(Panic) -> SearchStep { try step(try indices.nextBack()) }

    func debug(_ formatter: Formatter) throws(Panic) -> FmtResult {
        let haystackField = (Str("haystack"), debugValue(haystack, Str.Debug.self))
        let indicesField = (Str("char_indices"), debugValue(indices, CharIndices.Debug.self))
        let (name, needles): (StaticString, [Unicode.Scalar]) =
            switch kind {
            case .array(let needles): ("CharArraySearcher", needles)
            case .arrayRef(let needles): ("CharArrayRefSearcher", needles)
            case .slice(let needles): ("CharSliceSearcher", needles)
            case .predicate: ("CharPredicateSearcher", [])
            }
        if case .predicate = kind {
            return try Formatter.debugStruct(formatter, Str(name), [haystackField, indicesField])
        }
        let tuple = try DebugTuple(formatter, Str(name))
        try tuple.field(DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
            try Formatter.debugStruct(
                inner, Str("MultiCharEqSearcher"),
                [
                    (Str("char_eq"), debugValue(needles[...], Slices<Unicode.Scalar>.Debug<Char.Debug>.self)),
                    haystackField, indicesField,
                ])
        })
        return try tuple.finish()
    }
}

/// The `Debug` of the iterators of a search of text, as Rust's types of them write themselves:
/// `SplitInternal` and its searcher's state, wrapped in the name of the method's type.

extension SplitPieces {
    /// `SplitInternal { start, end, matcher, allow_trailing_empty, finished }`.
    func debug(_ formatter: Formatter) throws(Panic) -> FmtResult {
        let searcher = matcher
        return try Formatter.debugStruct(
            formatter, Str("SplitInternal"),
            [
                (Str("start"), debugValue(Swift.UInt(start), Integer<Swift.UInt>.Debug.self)),
                (Str("end"), debugValue(Swift.UInt(end), Integer<Swift.UInt>.Debug.self)),
                (Str("matcher"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try searcher.debug(inner) }),
                (Str("allow_trailing_empty"), debugValue(allowTrailingEmpty, Boolean.Debug.self)),
                (Str("finished"), debugValue(finished, Boolean.Debug.self)),
            ])
    }
}

/// `Name(inner)`.
func debugWrapped(
    _ name: StaticString, _ formatter: Formatter, _ inner: @escaping (Formatter) throws(Panic) -> FmtResult
) throws(Panic) -> FmtResult {
    let tuple = try DebugTuple(formatter, Str(name))
    try tuple.field(DynDebug(inner))
    return try tuple.finish()
}

extension StrSplit {
    /// `Split`, `RSplit`, `SplitTerminator`, `RSplitTerminator`, `SplitN`, `RSplitN` and
    /// `SplitInclusive`, by how the split was made.
    func debug(_ formatter: Formatter) throws(Panic) -> FmtResult {
        let split = pieces
        let splitInternal = { (inner: Formatter) throws(Panic) -> FmtResult in try split.debug(inner) }
        if case .inclusive = piecing {
            return try Formatter.debugStruct(formatter, Str("SplitInclusive"), [(Str("0"), DynDebug(splitInternal))])
        }
        if let count = limit {
            let name: StaticString = from == .front ? "SplitN" : "RSplitN"
            return try debugWrapped(name, formatter) { (inner: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(
                    inner, Str("SplitNInternal"),
                    [
                        (Str("iter"), DynDebug(splitInternal)),
                        (Str("count"), debugValue(count, Integer<Swift.UInt>.Debug.self)),
                    ])
            }
        }
        let name: StaticString =
            switch (split.trailing, from) {
            case (.kept, .front): "Split"
            case (.kept, .back): "RSplit"
            case (.dropped, .front): "SplitTerminator"
            case (.dropped, .back): "RSplitTerminator"
            }
        return try debugWrapped(name, formatter, splitInternal)
    }

    public enum Debug: DebugWitness {
        public typealias Value = StrSplit

        public static func fmt(_ value: StrSplit, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debug(formatter)
        }
    }
}

extension SplitWhitespace {
    /// `SplitWhitespace { inner: Filter { iter: Split(..) } }`.
    public enum Debug: DebugWitness {
        public typealias Value = SplitWhitespace

        public static func fmt(_ value: SplitWhitespace, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let split = value.split
            let filter = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(
                    inner, Str("Filter"),
                    [(Str("iter"), DynDebug { (held: Formatter) throws(Panic) -> FmtResult in try split.debug(held) })])
            }
            return try Formatter.debugStruct(formatter, Str("SplitWhitespace"), [(Str("inner"), filter)])
        }
    }
}

extension StrMatches {
    /// `Matches(MatchesInternal(searcher))`, or `RMatches`.
    func debug(_ name: StaticString, _ internalName: StaticString, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let searcher = matcher
        return try debugWrapped(name, formatter) { (inner: Formatter) throws(Panic) -> FmtResult in
            try debugWrapped(internalName, inner) { (held: Formatter) throws(Panic) -> FmtResult in try searcher.debug(held) }
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = StrMatches

        public static func fmt(_ value: StrMatches, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debug(value.from == .front ? "Matches" : "RMatches", "MatchesInternal", formatter)
        }
    }
}

extension StrMatchIndices {
    /// `MatchIndices(MatchIndicesInternal(searcher))`, or `RMatchIndices`.
    public enum Debug: DebugWitness {
        public typealias Value = StrMatchIndices

        public static func fmt(_ value: StrMatchIndices, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let name: StaticString = value.matches.from == .front ? "MatchIndices" : "RMatchIndices"
            return try value.matches.debug(name, "MatchIndicesInternal", formatter)
        }
    }
}

/// `Lines`: the text split after each `\n`, as `split_inclusive('\n')` splits it, each line
/// without its `\n`, or its `\r\n`.
public final class StrLines: Iter<Str> {
    let split: StrSplit

    init(_ split: StrSplit) {
        self.split = split
    }

    /// `LinesMap`: the line without the `\n` it ends with, then without a `\r` before it.
    static func line(_ piece: Str) -> Str {
        guard piece.bytes.last == 0x0A else { return piece }
        let line = piece.bytes.dropLast()
        guard line.last == 0x0D else { return Str(bytes: line) }
        return Str(bytes: line.dropLast())
    }

    override func nextImpl() throws(Panic) -> Str? { try split.next().map(StrLines.line) }
    override func nextBackImpl() throws(Panic) -> Str? { try split.nextBack().map(StrLines.line) }

    public enum Clone: CloneWitness {
        public typealias Value = StrLines

        public static func clone(_ value: StrLines, at location: Location) throws(Panic) -> StrLines {
            StrLines(try value.split.cloned()).dropsAs(value)
        }
    }

    /// `Lines(Map { iter: SplitInclusive { 0: .. } })`.
    public enum Debug: DebugWitness {
        public typealias Value = StrLines

        public static func fmt(_ value: StrLines, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let split = value.split
            return try debugWrapped("Lines", formatter) { (inner: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(
                    inner, Str("Map"),
                    [(Str("iter"), DynDebug { (held: Formatter) throws(Panic) -> FmtResult in try split.debug(held) })])
            }
        }
    }
}

/// `SplitAsciiWhitespace`: the text's bytes split at each one that is ASCII whitespace, the
/// empty runs passed over, each run its text.
public final class SplitAsciiWhitespace: Iter<Str> {
    let runs: SlicePieces<UInt8, ArraySlice<UInt8>>

    init(_ runs: SlicePieces<UInt8, ArraySlice<UInt8>>) {
        self.runs = runs
    }

    override func nextImpl() throws(Panic) -> Str? {
        while let run = try runs.next() {
            if !run.isEmpty { return Str(bytes: run) }
        }
        return nil
    }

    override func nextBackImpl() throws(Panic) -> Str? {
        while let run = try runs.nextBack() {
            if !run.isEmpty { return Str(bytes: run) }
        }
        return nil
    }

    public enum Clone: CloneWitness {
        public typealias Value = SplitAsciiWhitespace

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            SplitAsciiWhitespace(try value.runs.cloned()).dropsAs(value)
        }
    }

    /// `SplitAsciiWhitespace { inner: Map { iter: Filter { iter: Split { v, finished } } } }`.
    public enum Debug: DebugWitness {
        public typealias Value = SplitAsciiWhitespace

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let runs = value.runs
            let split = DynDebug { (held: Formatter) throws(Panic) -> FmtResult in
                try SlicePieces<UInt8, ArraySlice<UInt8>>.Debug<Integer<UInt8>.Debug>.fmt(runs, held)
            }
            let filter = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(inner, Str("Filter"), [(Str("iter"), split)])
            }
            let map = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(inner, Str("Map"), [(Str("iter"), filter)])
            }
            return try Formatter.debugStruct(formatter, Str("SplitAsciiWhitespace"), [(Str("inner"), map)])
        }
    }
}

extension Str {
    /// `lines`: `split_inclusive('\n')`, each line without its line ending.
    public func lines() -> StrLines {
        StrLines(StrSplit(pieces(.char("\n"), .dropped), from: .front, .inclusive, limit: nil))
    }

    /// `split_ascii_whitespace`: the bytes split at ASCII whitespace, the empty runs passed over.
    public func splitAsciiWhitespace() -> SplitAsciiWhitespace {
        SplitAsciiWhitespace(Slices<UInt8>.split(bytes, SlicePredicate { (byte: UInt8) throws(Panic) -> Swift.Bool in
            Char.isAsciiWhitespace(Unicode.Scalar(byte))
        }))
    }
}

/// The pieces of a search of text the IR names alike, `SplitN`, `RSplit`, `SplitTerminator`,
/// `SplitInclusive`, `Matches`, `SplitAsciiWhitespace` and their kin: each cloned and written by
/// the runtime's class it is.
public enum StrPiecesClone: CloneWitness {
    public typealias Value = Iter<Str>

    public static func clone(_ value: Iter<Str>, at location: Location) throws(Panic) -> Iter<Str> {
        if let split = value as? StrSplit { return try split.cloned() }
        if let matches = value as? StrMatches { return try StrMatches.Clone.clone(matches, at: location) }
        if let whitespace = value as? SplitAsciiWhitespace {
            return try SplitAsciiWhitespace.Clone.clone(whitespace, at: location)
        }
        fatalError("rydshift: a clone of the pieces of a search of text no search made")
    }
}

public enum StrPiecesDebug: DebugWitness {
    public typealias Value = Iter<Str>

    public static func fmt(_ value: Iter<Str>, _ formatter: Formatter) throws(Panic) -> FmtResult {
        if let split = value as? StrSplit { return try split.debug(formatter) }
        if let matches = value as? StrMatches { return try StrMatches.Debug.fmt(matches, formatter) }
        if let whitespace = value as? SplitAsciiWhitespace {
            return try SplitAsciiWhitespace.Debug.fmt(whitespace, formatter)
        }
        fatalError("rydshift: the `Debug` of the pieces of a search of text no search made")
    }
}

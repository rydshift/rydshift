/// The `Debug` of a slice's iterators of runs and windows, as each of Rust's types of them writes
/// itself: what is left of the slice as `v`, and what each keeps beside it.

extension SliceRuns {
    /// What is left of the slice.
    func left() -> ArraySlice<T> {
        ArraySlice((start..<end).map(element))
    }

    /// `name { v, finished }`.
    func debugAs<Element: DebugWitness>(
        _ name: StaticString, _ formatter: Formatter, _ element: Element.Type
    ) throws(Panic) -> FmtResult where Element.Value == T {
        try Formatter.debugStruct(
            formatter, Str(name),
            [
                (Str("v"), debugValue(left(), Slices<T>.Debug<Element>.self)),
                (Str("finished"), debugValue(finished, Boolean.Debug.self)),
            ])
    }

    /// Rust's name of the type that steps these runs: from the front, or from the back.
    func name(backward: Swift.Bool) -> StaticString {
        switch (cut, lending, backward) {
        case (.split, .shared, false): "Split"
        case (.split, .mutable, false): "SplitMut"
        case (.split, .shared, true): "RSplit"
        case (.split, .mutable, true): "RSplitMut"
        case (.inclusive, .shared, _): "SplitInclusive"
        case (.inclusive, .mutable, _): "SplitInclusiveMut"
        }
    }
}

extension SlicePieces {
    /// `Split`, `SplitInclusive` and `RSplit` write their runs; `SplitN` and `RSplitN` the
    /// `GenericSplitN` of the runs and the count left.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = SlicePieces<T, Piece>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let runs = value.runs
            let runsName = runs.name(backward: value.backward)
            guard let count = value.count else { return try runs.debugAs(runsName, formatter, Element.self) }
            let generic = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                try Formatter.debugStruct(
                    inner, Str("GenericSplitN"),
                    [
                        (Str("iter"), DynDebug { (held: Formatter) throws(Panic) -> FmtResult in
                            try runs.debugAs(runsName, held, Element.self)
                        }),
                        (Str("count"), debugValue(count, Integer<Swift.UInt>.Debug.self)),
                    ])
            }
            let name: StaticString =
                switch (value.backward, runs.lending) {
                case (false, .shared): "SplitN"
                case (false, .mutable): "SplitNMut"
                case (true, .shared): "RSplitN"
                case (true, .mutable): "RSplitNMut"
                }
            return try Formatter.debugStruct(formatter, Str(name), [(Str("inner"), generic)])
        }
    }
}

/// `name { v, chunk_size }`, or `name { v, rem, chunk_size }` where it leaves a remainder.
func debugChunks<T, Element: DebugWitness>(
    _ name: StaticString, _ formatter: Formatter, _ left: ArraySlice<T>, _ rem: ArraySlice<T>?,
    _ size: Swift.Int, _ element: Element.Type
) throws(Panic) -> FmtResult where Element.Value == T {
    var fields = [(Str("v"), debugValue(left, Slices<T>.Debug<Element>.self))]
    if let rem { fields.append((Str("rem"), debugValue(rem, Slices<T>.Debug<Element>.self))) }
    fields.append((Str("chunk_size"), debugValue(Swift.UInt(size), Integer<Swift.UInt>.Debug.self)))
    return try Formatter.debugStruct(formatter, Str(name), fields)
}

extension Chunks {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = Chunks<T>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugChunks("Chunks", formatter, value.slice, nil, value.size, Element.self)
        }
    }
}

extension ChunksExact {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = ChunksExact<T>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugChunks("ChunksExact", formatter, value.slice, value.rem, value.size, Element.self)
        }
    }
}

extension RChunks {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = RChunks<T>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugChunks("RChunks", formatter, value.slice, nil, value.size, Element.self)
        }
    }
}

extension RChunksExact {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = RChunksExact<T>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugChunks("RChunksExact", formatter, value.slice, value.rem, value.size, Element.self)
        }
    }
}

extension Windows {
    /// `Windows { v, size }`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = Windows<T>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Windows"),
                [
                    (Str("v"), debugValue(value.slice, Slices<T>.Debug<Element>.self)),
                    (Str("size"), debugValue(Swift.UInt(value.size), Integer<Swift.UInt>.Debug.self)),
                ])
        }
    }
}

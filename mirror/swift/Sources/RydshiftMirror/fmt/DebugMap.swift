/// `fmt::DebugMap`: keys and values between braces, as Rust's writes them. Under `{:#?}` a key
/// and its value are written through one `PadAdapter`, so the value goes on the key's line.
public final class DebugMap {
    var formatter: Formatter
    var result: FmtResult
    var hasFields = false
    var hasKey = false
    var adapter: PadAdapter

    init(_ formatter: Formatter) throws(Panic) {
        self.formatter = formatter
        adapter = PadAdapter(formatter.sink)
        result = try formatter.written("{")
    }

    public func replace(with other: DebugMap) -> DebugMap {
        swap(with: other)
        return other
    }

    public func swap(with other: DebugMap) {
        if self === other { return }
        Swift.swap(&formatter, &other.formatter)
        Swift.swap(&result, &other.result)
        Swift.swap(&hasFields, &other.hasFields)
        Swift.swap(&hasKey, &other.hasKey)
        Swift.swap(&adapter, &other.adapter)
    }

    @discardableResult
    public func key(_ key: DynDebug) throws(Panic) -> DebugMap {
        try keyed(key)
        return self
    }

    func keyed(_ key: DynDebug) throws(Panic) {
        guard case .ok = result else { return }
        guard !hasKey else {
            try Panics.raise(
                "attempted to begin a new map entry without completing the previous one",
                at: StdLocations.current.text.debugMap)
        }
        if formatter.alternate {
            if !hasFields, case .err(let error) = try formatter.written("\n") {
                result = .err(error)
                return
            }
            adapter = PadAdapter(formatter.sink)
            let writer = formatter.wrapped(adapter)
            if case .err(let error) = try key.render(writer) {
                result = .err(error)
                return
            }
            if case .err(let error) = try writer.written(": ") {
                result = .err(error)
                return
            }
        } else {
            if hasFields, case .err(let error) = try formatter.written(", ") {
                result = .err(error)
                return
            }
            if case .err(let error) = try key.render(formatter) {
                result = .err(error)
                return
            }
            if case .err(let error) = try formatter.written(": ") {
                result = .err(error)
                return
            }
        }
        hasKey = true
    }

    @discardableResult
    public func value(_ value: DynDebug) throws(Panic) -> DebugMap {
        try valued(value)
        return self
    }

    func valued(_ value: DynDebug) throws(Panic) {
        defer { hasFields = true }
        guard case .ok = result else { return }
        guard hasKey else {
            try Panics.raise("attempted to format a map value before its key", at: StdLocations.current.text.debugMap)
        }
        if formatter.alternate {
            let writer = formatter.wrapped(adapter)
            if case .err(let error) = try value.render(writer) {
                result = .err(error)
                return
            }
            if case .err(let error) = try writer.written(",\n") {
                result = .err(error)
                return
            }
        } else if case .err(let error) = try value.render(formatter) {
            result = .err(error)
            return
        }
        hasKey = false
    }

    @discardableResult
    public func entry(_ key: DynDebug, _ value: DynDebug) throws(Panic) -> DebugMap {
        try keyed(key)
        try valued(value)
        return self
    }

    /// `entries`: each item's key and value, written by `Key`'s and `Value`'s `Debug`.
    @discardableResult
    public func entries<Key: DebugWitness, Value: DebugWitness>(
        _ items: Iter<(Key.Value, Value.Value)>, _ key: Key.Type, _ value: Value.Type
    ) throws(Panic) -> DebugMap {
        let result = try items.owning { () throws(Panic) -> DebugMap in
            while let item = try items.next(at: StdLocations.current.iterators.debugMapEntriesNext) {
                _ = try items.discarding(item) { () throws(Panic) in
                    try entry(
                        DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                            try Key.fmt(item.0, inner)
                        },
                        DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                            try Value.fmt(item.1, inner)
                        })
                }
            }
            return self
        }
        try items.drop()
        return result
    }

    /// `finish_non_exhaustive`: `..` where the entries end.
    public func finishNonExhaustive() throws(Panic) -> FmtResult {
        guard case .ok = result else { return result }
        guard !hasKey else {
            try Panics.raise("attempted to finish a map with a partial entry", at: StdLocations.current.text.debugMap)
        }
        if !hasFields {
            result = try formatter.written("..}")
        } else if formatter.alternate {
            let writer = formatter.wrapped(PadAdapter(formatter.sink))
            result = try writer.written("..\n")
            if case .ok = result { result = try formatter.written("}") }
        } else {
            result = try formatter.written(", ..}")
        }
        return result
    }

    public func finish() throws(Panic) -> FmtResult {
        guard case .ok = result else { return result }
        guard !hasKey else {
            try Panics.raise("attempted to finish a map with a partial entry", at: StdLocations.current.text.debugMap)
        }
        result = try formatter.written("}")
        return result
    }

    /// A map of `entries`, each key written by `Key`'s `Debug` and each value by `Value`'s.
    static func entries<Key: DebugWitness, Value: DebugWitness>(
        _ formatter: Formatter, _ entries: [(Key.Value, Value.Value)], _ key: Key.Type, _ value: Value.Type
    ) throws(Panic) -> FmtResult {
        let map = try DebugMap(formatter)
        for (held, valued) in entries {
            try map.entry(
                DynDebug { (inner) throws(Panic) -> FmtResult in try Key.fmt(held, inner) },
                DynDebug { (inner) throws(Panic) -> FmtResult in try Value.fmt(valued, inner) })
        }
        return try map.finish()
    }
}

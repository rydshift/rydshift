/// `fmt::DebugMap`: keys and values between braces, as Rust's writes them. Under `{:#?}` a key
/// and its value are written through one `PadAdapter`, so the value goes on the key's line.
public final class DebugMap {
    let formatter: Formatter
    var result: FmtResult
    var hasFields = false
    var hasKey = false
    var adapter: PadAdapter

    init(_ formatter: Formatter) throws(Panic) {
        self.formatter = formatter
        adapter = PadAdapter(formatter.sink)
        result = try formatter.written("{")
    }

    public func key(_ key: DynDebug) throws(Panic) {
        guard case .ok = result else { return }
        guard !hasKey else {
            try Panics.raise("attempted to begin a new map entry without completing the previous one")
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

    public func value(_ value: DynDebug) throws(Panic) {
        defer { hasFields = true }
        guard case .ok = result else { return }
        guard hasKey else { try Panics.raise("attempted to format a map value before its key") }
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

    public func entry(_ key: DynDebug, _ value: DynDebug) throws(Panic) {
        try self.key(key)
        try self.value(value)
    }

    public func finish() throws(Panic) -> FmtResult {
        guard case .ok = result else { return result }
        guard !hasKey else { try Panics.raise("attempted to finish a map with a partial entry") }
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

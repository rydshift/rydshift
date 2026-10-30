/// `&dyn Debug`: a value with how its `Debug` writes it.
public struct DynDebug {
    let render: (Formatter) throws(Panic) -> FmtResult

    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult) {
        self.render = render
    }

    public enum Debug: DebugWitness {
        public typealias Value = DynDebug

        public static func fmt(_ value: DynDebug, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }
}

/// What `{:#?}` writes a field through: every line indented by four spaces, as Rust's
/// `PadAdapter` writes them.
final class PadAdapter: FormatSink {
    let inner: FormatSink
    var onNewline = true

    init(_ inner: FormatSink) {
        self.inner = inner
    }

    func write(_ bytes: ArraySlice<UInt8>) throws(Panic) -> Bool {
        var start = bytes.startIndex
        while start < bytes.endIndex {
            let end = bytes[start...].firstIndex(of: 0x0A).map { newline in newline + 1 } ?? bytes.endIndex
            if onNewline, !(try inner.write(Array("    ".utf8)[...])) { return false }
            onNewline = bytes[end - 1] == 0x0A
            if !(try inner.write(bytes[start..<end])) { return false }
            start = end
        }
        return true
    }
}

extension Formatter {
    /// A formatter with this one's options that writes to `sink`.
    func wrapped(_ sink: FormatSink) -> Formatter {
        let wrapped = Formatter(sink)
        wrapped.fill = fill
        wrapped.align = align
        wrapped.signPlus = signPlus
        wrapped.signMinus = signMinus
        wrapped.alternate = alternate
        wrapped.zeroPad = zeroPad
        wrapped.debugHex = debugHex
        wrapped.width = width
        wrapped.precision = precision
        return wrapped
    }

    func written(_ text: Swift.String) throws(Panic) -> FmtResult {
        try written(Array(text.utf8))
    }

    /// `Formatter::debug_struct_fieldN_finish`: `name` and each field, as `debug_struct` writes
    /// them.
    public static func debugStruct(
        _ formatter: Formatter, _ name: Str, _ fields: [(Str, DynDebug)]
    ) throws(Panic) -> FmtResult {
        let builder = try DebugStruct(formatter, name)
        for (field, value) in fields {
            try builder.field(field, value)
        }
        return try builder.finish()
    }

    /// `Formatter::debug_tuple_fieldN_finish`: `name` and each field, as `debug_tuple` writes
    /// them.
    public static func debugTuple(_ formatter: Formatter, _ name: Str, _ fields: [DynDebug])
        throws(Panic) -> FmtResult
    {
        let builder = try DebugTuple(formatter, name)
        for value in fields {
            try builder.field(value)
        }
        return try builder.finish()
    }
}

/// `fmt::DebugStruct`.
public final class DebugStruct {
    let formatter: Formatter
    var result: FmtResult
    var hasFields = false

    init(_ formatter: Formatter, _ name: Str) throws(Panic) {
        self.formatter = formatter
        result = try formatter.writeStr(name)
    }

    public func field(_ name: Str, _ value: DynDebug) throws(Panic) {
        if case .ok = result {
            result = try written(name, value)
        }
        hasFields = true
    }

    func written(_ name: Str, _ value: DynDebug) throws(Panic) -> FmtResult {
        if formatter.alternate {
            if !hasFields, case .err(let error) = try formatter.written(" {\n") { return .err(error) }
            let writer = formatter.wrapped(PadAdapter(formatter.sink))
            if case .err(let error) = try writer.writeStr(name) { return .err(error) }
            if case .err(let error) = try writer.written(": ") { return .err(error) }
            if case .err(let error) = try value.render(writer) { return .err(error) }
            return try writer.written(",\n")
        }
        if case .err(let error) = try formatter.written(hasFields ? ", " : " { ") { return .err(error) }
        if case .err(let error) = try formatter.writeStr(name) { return .err(error) }
        if case .err(let error) = try formatter.written(": ") { return .err(error) }
        return try value.render(formatter)
    }

    public func finish() throws(Panic) -> FmtResult {
        if hasFields, case .ok = result {
            result = try formatter.written(formatter.alternate ? "}" : " }")
        }
        return result
    }

    /// `DebugStruct::finish_non_exhaustive`: `..` where the fields end.
    public func finishNonExhaustive() throws(Panic) -> FmtResult {
        guard case .ok = result else { return result }
        if !hasFields {
            result = try formatter.written(" { .. }")
        } else if formatter.alternate {
            let writer = formatter.wrapped(PadAdapter(formatter.sink))
            result = try writer.written("..\n")
            if case .ok = result { result = try formatter.written("}") }
        } else {
            result = try formatter.written(", .. }")
        }
        return result
    }
}

/// `fmt::DebugTuple`.
public final class DebugTuple {
    let formatter: Formatter
    var result: FmtResult
    var fields = 0
    let emptyName: Bool

    init(_ formatter: Formatter, _ name: Str) throws(Panic) {
        self.formatter = formatter
        result = try formatter.writeStr(name)
        emptyName = name.bytes.isEmpty
    }

    public func field(_ value: DynDebug) throws(Panic) {
        if case .ok = result {
            result = try written(value)
        }
        fields += 1
    }

    func written(_ value: DynDebug) throws(Panic) -> FmtResult {
        if formatter.alternate {
            if fields == 0, case .err(let error) = try formatter.written("(\n") { return .err(error) }
            let writer = formatter.wrapped(PadAdapter(formatter.sink))
            if case .err(let error) = try value.render(writer) { return .err(error) }
            return try writer.written(",\n")
        }
        if case .err(let error) = try formatter.written(fields == 0 ? "(" : ", ") { return .err(error) }
        return try value.render(formatter)
    }

    public func finish() throws(Panic) -> FmtResult {
        if fields > 0, case .ok = result {
            if fields == 1, emptyName, !formatter.alternate,
                case .err(let error) = try formatter.written(",")
            {
                result = .err(error)
                return result
            }
            result = try formatter.written(")")
        }
        return result
    }
}

/// `fmt::DebugList` and `fmt::DebugSet`: entries between brackets, as Rust's `DebugInner` writes
/// them.
public final class DebugList {
    let formatter: Formatter
    var result: FmtResult
    var hasFields = false
    let close: Swift.String

    init(_ formatter: Formatter, open: Swift.String, close: Swift.String) throws(Panic) {
        self.formatter = formatter
        self.close = close
        result = try formatter.written(open)
    }

    public func entry(_ value: DynDebug) throws(Panic) {
        if case .ok = result {
            result = try written(value)
        }
        hasFields = true
    }

    func written(_ value: DynDebug) throws(Panic) -> FmtResult {
        if formatter.alternate {
            if !hasFields, case .err(let error) = try formatter.written("\n") { return .err(error) }
            let writer = formatter.wrapped(PadAdapter(formatter.sink))
            if case .err(let error) = try value.render(writer) { return .err(error) }
            return try writer.written(",\n")
        }
        if hasFields, case .err(let error) = try formatter.written(", ") { return .err(error) }
        return try value.render(formatter)
    }

    public func finish() throws(Panic) -> FmtResult {
        if case .ok = result {
            result = try formatter.written(close)
        }
        return result
    }

    /// A list of `values`, each written by `Element`'s `Debug`.
    static func entries<Element: DebugWitness>(
        _ formatter: Formatter, _ values: [Element.Value], _ element: Element.Type
    ) throws(Panic) -> FmtResult {
        let list = try DebugList(formatter, open: "[", close: "]")
        for value in values {
            try list.entry(DynDebug { (inner) throws(Panic) -> FmtResult in try Element.fmt(value, inner) })
        }
        return try list.finish()
    }
}

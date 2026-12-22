/// `dyn Debug`: a value with how its `Debug` writes it and how its owner drops it.
public struct DynDebug: PlacedObject {
    public var placeAddress: PlaceAddress?
    let render: (Formatter) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init(
        _ render: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        self.render = render
        self.glue = glue
        self.layout = layout
    }

    /// A field a `Debug` writes through, a derived impl's or the runtime's own, which the field
    /// borrows and only the builder reads: it owns nothing, and nothing measures it.
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult) {
        self.init(render, {}, RustLayout(size: 0, align: 1))
    }

    /// Drops the value it was made of, where it owns it.
    public func drop() throws(Panic) {
        try glue()
    }

    public enum Debug: DebugWitness {
        public typealias Value = DynDebug

        public static func fmt(_ value: DynDebug, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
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

    func writeStr(_ text: Str) throws(Panic) -> FmtResult {
        let bytes = text.bytes
        var start = bytes.startIndex
        while start < bytes.endIndex {
            let end = bytes[start...].firstIndex(of: 0x0A).map { newline in newline + 1 } ?? bytes.endIndex
            if onNewline, case .err(let error) = try inner.writeStr(Str("    ")) { return .err(error) }
            onNewline = bytes[end - 1] == 0x0A
            if case .err(let error) = try inner.writeStr(Str(bytes: bytes[start..<end])) {
                return .err(error)
            }
            start = end
        }
        return .ok(())
    }

    func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        try writeStr(Str(bytes: Char.utf8(character)[...]))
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

    /// `Formatter::debug_struct_fields_finish`: `name` and each of `names` with the value at its
    /// position, which must be as many.
    public func debugStructFieldsFinish(_ name: Str, _ names: ArraySlice<Str>, _ values: ArraySlice<DynDebug>)
        throws(Panic) -> FmtResult
    {
        guard names.count == values.count else {
            try Panics.raise(
                "assertion `left == right` failed\n  left: \(names.count)\n right: \(values.count)",
                at: StdLocations.current.text.debugStructFieldsFinish)
        }
        let builder = try DebugStruct(self, name)
        for (field, value) in zip(names, values) {
            try builder.field(field, value)
        }
        return try builder.finish()
    }

    /// `Formatter::debug_tuple_fields_finish`: `name` and each of `values`.
    public func debugTupleFieldsFinish(_ name: Str, _ values: ArraySlice<DynDebug>) throws(Panic) -> FmtResult {
        let builder = try DebugTuple(self, name)
        for value in values {
            try builder.field(value)
        }
        return try builder.finish()
    }

    /// `Formatter::debug_struct`, which writes `name` at once.
    public func debugStruct(_ name: Str) throws(Panic) -> DebugStruct {
        try DebugStruct(self, name)
    }

    /// `Formatter::debug_tuple`, which writes `name` at once.
    public func debugTuple(_ name: Str) throws(Panic) -> DebugTuple {
        try DebugTuple(self, name)
    }

    /// `Formatter::debug_list`.
    public func debugList() throws(Panic) -> DebugList {
        try DebugList(self, open: "[", close: "]")
    }

    /// `Formatter::debug_set`, written as a list between braces.
    public func debugSet() throws(Panic) -> DebugList {
        try DebugList(self, open: "{", close: "}", entries: StdLocations.current.iterators.debugSetEntriesNext)
    }

    /// `Formatter::debug_map`.
    public func debugMap() throws(Panic) -> DebugMap {
        try DebugMap(self)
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
    var formatter: Formatter
    var result: FmtResult
    var hasFields = false

    init(_ formatter: Formatter, _ name: Str) throws(Panic) {
        self.formatter = formatter
        result = try formatter.writeStr(name)
    }

    convenience init(_ formatter: Formatter, _ name: StaticString) throws(Panic) {
        try self.init(formatter, Str(name))
    }

    public func replace(with other: DebugStruct) -> DebugStruct {
        swap(with: other)
        return other
    }

    public func swap(with other: DebugStruct) {
        if self === other { return }
        Swift.swap(&formatter, &other.formatter)
        Swift.swap(&result, &other.result)
        Swift.swap(&hasFields, &other.hasFields)
    }

    @discardableResult
    public func field(_ name: Str, _ value: DynDebug) throws(Panic) -> DebugStruct {
        if case .ok = result {
            result = try written(name, value)
        }
        hasFields = true
        return self
    }

    @discardableResult
    public func field(_ name: StaticString, _ value: DynDebug) throws(Panic) -> DebugStruct {
        try field(Str(name), value)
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
    var formatter: Formatter
    var result: FmtResult
    var fields = 0
    var emptyName: Bool

    init(_ formatter: Formatter, _ name: Str) throws(Panic) {
        self.formatter = formatter
        result = try formatter.writeStr(name)
        emptyName = name.bytes.isEmpty
    }

    convenience init(_ formatter: Formatter, _ name: StaticString) throws(Panic) {
        try self.init(formatter, Str(name))
    }

    public func replace(with other: DebugTuple) -> DebugTuple {
        swap(with: other)
        return other
    }

    public func swap(with other: DebugTuple) {
        if self === other { return }
        Swift.swap(&formatter, &other.formatter)
        Swift.swap(&result, &other.result)
        Swift.swap(&fields, &other.fields)
        Swift.swap(&emptyName, &other.emptyName)
    }

    @discardableResult
    public func field(_ value: DynDebug) throws(Panic) -> DebugTuple {
        if case .ok = result {
            result = try written(value)
        }
        fields += 1
        return self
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

    /// `DebugTuple::finish_non_exhaustive`: `..` where the fields end.
    public func finishNonExhaustive() throws(Panic) -> FmtResult {
        guard case .ok = result else { return result }
        if fields == 0 {
            result = try formatter.written("(..)")
        } else if formatter.alternate {
            let writer = formatter.wrapped(PadAdapter(formatter.sink))
            result = try writer.written("..\n")
            if case .ok = result { result = try formatter.written(")") }
        } else {
            result = try formatter.written(", ..)")
        }
        return result
    }
}

/// `fmt::DebugList` and `fmt::DebugSet`: entries between brackets, as Rust's `DebugInner` writes
/// them.
public final class DebugList {
    var formatter: Formatter
    var result: FmtResult
    var hasFields = false
    var close: Swift.String
    /// Where its `entries` steps the iterator it is handed: a list's, or a set's.
    var entriesSite: Location

    init(
        _ formatter: Formatter, open: Swift.String, close: Swift.String,
        entries: Location = StdLocations.current.iterators.debugListEntriesNext
    ) throws(Panic) {
        self.formatter = formatter
        self.close = close
        entriesSite = entries
        result = try formatter.written(open)
    }

    public func replace(with other: DebugList) -> DebugList {
        swap(with: other)
        return other
    }

    public func swap(with other: DebugList) {
        if self === other { return }
        Swift.swap(&formatter, &other.formatter)
        Swift.swap(&result, &other.result)
        Swift.swap(&hasFields, &other.hasFields)
        Swift.swap(&close, &other.close)
        Swift.swap(&entriesSite, &other.entriesSite)
    }

    @discardableResult
    public func entry(_ value: DynDebug) throws(Panic) -> DebugList {
        if case .ok = result {
            result = try written(value)
        }
        hasFields = true
        return self
    }

    /// `entries`: each item, written by `Element`'s `Debug`.
    @discardableResult
    public func entries<Element: DebugWitness>(_ items: Iter<Element.Value>, _ element: Element.Type)
        throws(Panic) -> DebugList
    {
        let result = try items.owning { () throws(Panic) -> DebugList in
            while let item = try items.next(at: entriesSite) {
                _ = try items.discarding(item) { () throws(Panic) in
                    try entry(DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try Element.fmt(item, inner)
                    })
                }
            }
            return self
        }
        try items.drop()
        return result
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

    /// `finish_non_exhaustive`: `..` where the entries end. A list's, unlike a set's, gives what
    /// it wrote without keeping it, as Rust's `DebugList` does.
    public func finishNonExhaustive() throws(Panic) -> FmtResult {
        guard case .ok = result else { return result }
        let ended: FmtResult
        if !hasFields {
            ended = try formatter.written(".." + close)
        } else if formatter.alternate {
            let writer = formatter.wrapped(PadAdapter(formatter.sink))
            let dots = try writer.written("..\n")
            if case .ok = dots { ended = try formatter.written(close) } else { ended = dots }
        } else {
            ended = try formatter.written(", .." + close)
        }
        if close != "]" { result = ended }
        return ended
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

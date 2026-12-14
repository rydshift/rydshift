/// `io::LineWriter<W>`: a `BufWriter` written through `LineWriterShim`'s rules, so whole lines go to
/// the writer it wraps at once and a partial line waits in the buffer, as Rust's writes them.
public final class LineWriter<Writer> {
    public let inner: BufWriter<Writer>

    init(_ inner: BufWriter<Writer>) { self.inner = inner }

    public static func withCapacity<Writing: IoWriteWitness>(
        _ capacity: Swift.UInt, _ inner: Writer, _ writing: Writing.Type
    ) throws(Panic) -> LineWriter<Writer> where Writing.Value == Writer {
        LineWriter(try BufWriter.withCapacity(capacity, inner, writing))
    }

    /// `LineWriter::new`: lines are seldom long, so its buffer is a kibibyte.
    public static func new<Writing: IoWriteWitness>(_ inner: Writer, _ writing: Writing.Type) throws(Panic)
        -> LineWriter<Writer> where Writing.Value == Writer
    {
        try withCapacity(1024, inner, writing)
    }

    /// `mem::replace` of the writer a `&mut` is, and an assignment through one: its `BufWriter`
    /// takes what `other`'s holds.
    public func replace(with other: LineWriter<Writer>) -> LineWriter<Writer> {
        swap(with: other)
        return other
    }

    /// `mem::swap` of two line writers.
    public func swap(with other: LineWriter<Writer>) {
        if self === other { return }
        inner.swap(with: other.inner)
    }

    /// The writer unsized, of `buffered`, its `BufWriter` unsized.
    public func around<Object>(_ buffered: BufWriter<Object>) -> LineWriter<Object> { LineWriter<Object>(buffered) }

    public func getRef() -> Writer { inner.inner }
    public func getMut() -> MutRef<Writer> { inner.innerPlace }

    /// `into_inner`: its `BufWriter`'s, the error's writer this line writer again.
    public func intoInner() throws(Panic) -> RustResult<Writer, IntoInnerError<LineWriter<Writer>>> {
        switch try inner.intoInner() {
        case .ok(let writer): return .ok(writer)
        case .err(let error): return .err(IntoInnerError(self, error.failure))
        }
    }

    /// The drop of a line writer: its `BufWriter`'s.
    public func flushOnDrop() throws(Panic) { try inner.flushOnDrop() }

    /// `flush_if_completed_line`: what is buffered flushed where it ends a line.
    func flushIfCompletedLine() throws(Panic) -> RustResult<(), IoError> {
        inner.buf.elements.last == 0x0A ? try inner.flushBuf() : .ok(())
    }
}

/// The witness of `Write` of every `LineWriter`.
public enum LineWriterWrite<Writer>: IoWriteWitness {
    public typealias Value = LineWriter<Writer>

    static func buffered(_ writer: LineWriter<Writer>) -> MutRef<BufWriter<Writer>> {
        MutRef(get: { writer.inner }, set: { _ in })
    }

    public static func write(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = writer.value
        let buffer = held.inner
        guard let newline = bytes.lastIndex(of: 0x0A) else {
            if case .err(let error) = try held.flushIfCompletedLine() { return .err(error) }
            return try BufWriterWrite<Writer>.write(buffered(held), bytes)
        }
        let newlineEnd = newline - bytes.startIndex + 1
        if case .err(let error) = try buffer.flushBuf() { return .err(error) }
        let count: Swift.UInt
        switch try buffer.writeInner(buffer.innerPlace, bytes.prefix(newlineEnd)) {
        case .err(let error): return .err(error)
        case .ok(let written): count = written
        }
        if count == 0 { return .ok(0) }
        let room = Swift.Int(buffer.capacity())
        let tail: ArraySlice<UInt8>
        if count >= Swift.UInt(newlineEnd) {
            guard count <= Swift.UInt(bytes.count) else {
                try Panics.raise(
                    "range start index \(count) out of range for slice of length \(bytes.count)",
                    at: StdLocations.current.text.lineWriterShimTail)
            }
            tail = bytes.dropFirst(Swift.Int(count))
            if tail.count >= room { return .ok(count) }
            return .ok(count + Swift.UInt(buffer.writeToBuf(tail)))
        }
        let flushed = Swift.Int(count)
        if newlineEnd - flushed <= room {
            tail = bytes.dropFirst(flushed).prefix(newlineEnd - flushed)
        } else {
            let scanned = bytes.dropFirst(flushed).prefix(room)
            tail = scanned.lastIndex(of: 0x0A).map { value in scanned[...value] } ?? scanned
        }
        return .ok(Swift.UInt(flushed + buffer.writeToBuf(tail)))
    }

    public static func flush(_ writer: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> {
        try BufWriterWrite<Writer>.flush(buffered(writer.value))
    }

    public static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let held = writer.value
        let buffer = held.inner
        guard let newline = bytes.lastIndex(of: 0x0A) else {
            if case .err(let error) = try held.flushIfCompletedLine() { return .err(error) }
            return try BufWriterWrite<Writer>.writeAll(buffered(held), bytes)
        }
        let lines = bytes[...newline]
        let tail = bytes[(newline + 1)...]
        if buffer.buf.elements.isEmpty {
            if case .err(let error) = try buffer.writeAllInner(buffer.innerPlace, lines) { return .err(error) }
        } else {
            if case .err(let error) = try BufWriterWrite<Writer>.writeAll(buffered(held), lines) { return .err(error) }
            if case .err(let error) = try buffer.flushBuf() { return .err(error) }
        }
        return try BufWriterWrite<Writer>.writeAll(buffered(held), tail)
    }

    /// `LineWriterShim::write_vectored`: every buffer up to the last that ends a line written
    /// straight, what follows buffered.
    public static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = writer.value
        let buffer = held.inner
        guard buffer.isWriteVectoredInner(buffer.inner) else {
            guard let first = buffers.first(where: { value in !value.isEmpty }) else { return .ok(0) }
            return try write(writer, first)
        }
        let scanned = buffers.prefix(1024)
        guard let last = scanned.lastIndex(where: { value in value.contains(0x0A) }) else {
            if case .err(let error) = try held.flushIfCompletedLine() { return .err(error) }
            return try BufWriterWrite<Writer>.writeVectored(buffered(held), scanned)
        }
        if case .err(let error) = try buffer.flushBuf() { return .err(error) }
        let lines = scanned[...last]
        let flushed: Swift.UInt
        switch try buffer.writeVectoredInner(buffer.innerPlace, lines) {
        case .err(let error): return .err(error)
        case .ok(let count): flushed = count
        }
        if flushed == 0 { return .ok(0) }
        var linesLength: Swift.UInt = 0
        for line in lines {
            linesLength += Swift.UInt(line.count)
            if flushed < linesLength { return .ok(flushed) }
        }
        var bufferedCount = 0
        for part in scanned[(last + 1)...] where !part.isEmpty {
            let taken = buffer.writeToBuf(part)
            if taken == 0 { break }
            bufferedCount += taken
        }
        return .ok(flushed + Swift.UInt(bufferedCount))
    }

    public static func isWriteVectored(_ writer: Value) -> Swift.Bool {
        writer.inner.isWriteVectoredInner(writer.inner.inner)
    }
}

/// `Debug`: the writer, and how much of the buffer is filled of its capacity, and no more.
public enum LineWriterDebug<Inner: DebugWitness>: DebugWitness {
    public typealias Value = LineWriter<Inner.Value>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let counted = Array("\(value.inner.buf.elements.count)/\(value.inner.buf.capacity)".utf8)
        let builder = try DebugStruct(formatter, Str("LineWriter"))
        try builder.field(Str("writer"), debugValue(value.inner.inner, Inner.self))
        try builder.field(
            Str("buffer"),
            DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str(bytes: counted[...])) })
        return try builder.finishNonExhaustive()
    }
}

/// What a `BufWriter` holds to write, which a view of it as a writer of a trait object shares.
final class WriteBuffer {
    var buf: Vec<UInt8>
    var panicked = false

    init(_ buf: Vec<UInt8>) { self.buf = buf }
}

/// `io::BufWriter<W>`: a writer written through a buffer of its own, as Rust's writes it, the writer
/// it wraps reached by the witness it was made with, so its drop flushes what it buffered through
/// it unless that writer panicked; and the errors a writer given back reports.
public final class BufWriter<Writer> {
    public var inner: Writer
    private var held: WriteBuffer

    var buf: Vec<UInt8> {
        get { held.buf }
        set { held.buf = newValue }
    }
    /// Whether the inner writer panicked in a write, which leaves the buffer to no flush.
    var panicked: Swift.Bool {
        get { held.panicked }
        set { held.panicked = newValue }
    }
    var writeInner: (MutRef<Writer>, ArraySlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    var writeAllInner: (MutRef<Writer>, ArraySlice<UInt8>) throws(Panic) -> RustResult<(), IoError>
    var flushInner: (MutRef<Writer>) throws(Panic) -> RustResult<(), IoError>
    var writeVectoredInner: (MutRef<Writer>, ArraySlice<ArraySlice<UInt8>>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    var isWriteVectoredInner: (Writer) -> Swift.Bool

    init<Writing: IoWriteWitness>(_ inner: Writer, _ buf: Vec<UInt8>, _ writing: Writing.Type) where Writing.Value == Writer {
        self.inner = inner
        self.held = WriteBuffer(buf)
        self.writeInner = { (place: MutRef<Writer>, bytes: ArraySlice<UInt8>) throws(Panic) in try Writing.write(place, bytes) }
        self.writeAllInner = { (place: MutRef<Writer>, bytes: ArraySlice<UInt8>) throws(Panic) in try Writing.writeAll(place, bytes) }
        self.flushInner = { (place: MutRef<Writer>) throws(Panic) in try Writing.flush(place) }
        self.writeVectoredInner = { (place: MutRef<Writer>, buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic) in
            try Writing.writeVectored(place, buffers)
        }
        self.isWriteVectoredInner = { (held: Writer) in Writing.isWriteVectored(held) }
    }

    public static func withCapacity<Writing: IoWriteWitness>(
        _ capacity: Swift.UInt, _ inner: Writer, _ writing: Writing.Type
    ) throws(Panic) -> BufWriter<Writer> where Writing.Value == Writer {
        BufWriter(inner, try Vec<UInt8>.withCapacity(capacity, .bytes), writing)
    }

    public static func new<Writing: IoWriteWitness>(_ inner: Writer, _ writing: Writing.Type) throws(Panic)
        -> BufWriter<Writer> where Writing.Value == Writer
    {
        try withCapacity(8 * 1024, inner, writing)
    }

    var innerPlace: MutRef<Writer> { MutRef(get: { self.inner }, set: { value in self.inner = value }) }

    /// `mem::replace` of the writer a `&mut` is, and an assignment through one: it takes what
    /// `other` holds, which `other`, given back, holds its old contents in.
    public func replace(with other: BufWriter<Writer>) -> BufWriter<Writer> {
        swap(with: other)
        return other
    }

    /// `mem::swap` of two writers: what each holds, and how each writes the writer it wraps.
    public func swap(with other: BufWriter<Writer>) {
        if self === other { return }
        Swift.swap(&inner, &other.inner)
        Swift.swap(&held, &other.held)
        Swift.swap(&writeInner, &other.writeInner)
        Swift.swap(&writeAllInner, &other.writeAllInner)
        Swift.swap(&flushInner, &other.flushInner)
        Swift.swap(&writeVectoredInner, &other.writeVectoredInner)
        Swift.swap(&isWriteVectoredInner, &other.isWriteVectoredInner)
    }

    /// A writer of `inner` that writes through what it is handed, with `buf` and its state.
    init(
        inner: Writer, buf: Vec<UInt8>, panicked: Swift.Bool,
        write: @escaping (MutRef<Writer>, ArraySlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>,
        writeAll: @escaping (MutRef<Writer>, ArraySlice<UInt8>) throws(Panic) -> RustResult<(), IoError>,
        flush: @escaping (MutRef<Writer>) throws(Panic) -> RustResult<(), IoError>,
        writeVectored: @escaping (MutRef<Writer>, ArraySlice<ArraySlice<UInt8>>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>,
        isWriteVectored: @escaping (Writer) -> Swift.Bool
    ) {
        self.inner = inner
        held = WriteBuffer(buf)
        held.panicked = panicked
        writeInner = write
        writeAllInner = writeAll
        flushInner = flush
        writeVectoredInner = writeVectored
        isWriteVectoredInner = isWriteVectored
    }

    /// This writer unsized: of `object`, a trait object made of what it writes to. The two share the
    /// buffer, and the object's `Write` is that of what it was made of.
    public func around<Object>(_ object: Object) -> BufWriter<Object> { BufWriter<Object>(object, viewing: self) }

    private init<Source>(_ object: Writer, viewing source: BufWriter<Source>) {
        inner = object
        held = source.held
        writeInner = { (_: MutRef<Writer>, bytes: ArraySlice<UInt8>) throws(Panic) in
            try source.writeInner(source.innerPlace, bytes)
        }
        writeAllInner = { (_: MutRef<Writer>, bytes: ArraySlice<UInt8>) throws(Panic) in
            try source.writeAllInner(source.innerPlace, bytes)
        }
        flushInner = { (_: MutRef<Writer>) throws(Panic) in try source.flushInner(source.innerPlace) }
        writeVectoredInner = { (_: MutRef<Writer>, buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic) in
            try source.writeVectoredInner(source.innerPlace, buffers)
        }
        isWriteVectoredInner = { (_: Writer) in source.isWriteVectoredInner(source.inner) }
    }

    var spare: Swift.Int { Swift.Int(buf.capacity) - buf.elements.count }

    /// `flush_buf`: every buffered byte written, those written taken off the front however it ends.
    public func flushBuf() throws(Panic) -> RustResult<(), IoError> {
        var written: Swift.UInt = 0
        let flushed: RustResult<(), IoError>
        do throws(Panic) {
            flushed = try writeBuffered(&written)
        } catch {
            buf.elements.removeFirst(Swift.Int(written))
            throw error
        }
        // What was written is taken off the front, which fails where a write said it wrote more
        // than was buffered, the buffer kept whole.
        guard written <= Swift.UInt(buf.elements.count) else {
            try Panics.raise(
                "range start index \(written) out of range for slice of length \(buf.elements.count)",
                at: StdLocations.current.text.bufWriterFlushConsumed)
        }
        buf.elements.removeFirst(Swift.Int(written))
        return flushed
    }

    /// `flush_buf`'s writes, counting into `written` what each took, as Rust's guard counts.
    func writeBuffered(_ written: inout Swift.UInt) throws(Panic) -> RustResult<(), IoError> {
        while written < Swift.UInt(buf.elements.count) {
            panicked = true
            let result = try writeInner(innerPlace, buf.elements[Swift.Int(written)...])
            panicked = false
            switch result {
            case .ok(0):
                return .err(IoError(kind: "WriteZero", message: "failed to write the buffered data"))
            case .ok(let count): written &+= count
            case .err(let error) where IoError.kind(error) == "Interrupted": continue
            case .err(let error): return .err(error)
            }
        }
        return .ok(())
    }

    /// `write_to_buf`: as much of `bytes` as the buffer has room for, and how much.
    func writeToBuf(_ bytes: ArraySlice<UInt8>) -> Swift.Int {
        let taken = Swift.min(spare, bytes.count)
        buf.elements.append(contentsOf: bytes.prefix(taken))
        return taken
    }

    /// A write the buffer would not hold: flushed first, then written straight where it fills the
    /// buffer, and otherwise buffered.
    func straight<Written>(
        _ bytes: ArraySlice<UInt8>, _ held: Written,
        _ written: () throws(Panic) -> RustResult<Written, IoError>
    ) throws(Panic) -> RustResult<Written, IoError> {
        if bytes.count > spare, case .err(let error) = try flushBuf() { return .err(error) }
        if bytes.count >= Swift.Int(buf.capacity) {
            panicked = true
            let result = try written()
            panicked = false
            return result
        }
        buf.elements.append(contentsOf: bytes)
        return .ok(held)
    }

    /// The drop of a `BufWriter`: what it buffers flushed, its failure ignored, unless its writer
    /// panicked.
    public func flushOnDrop() throws(Panic) {
        if !panicked { _ = try flushBuf() }
    }

    public func getRef() -> Writer { inner }
    public func getMut() -> MutRef<Writer> { innerPlace }
    public func buffer() -> ArraySlice<UInt8> { buf.elements[...] }
    public func capacity() -> Swift.UInt { buf.capacity }

    /// `into_parts`: the writer, and what is buffered, or a `WriterPanicked` of it.
    public func intoParts() -> (Writer, RustResult<Vec<UInt8>, WriterPanicked>) {
        let taken = buf
        buf = Vec<UInt8>(growth: .bytes)
        return (inner, panicked ? .err(WriterPanicked(taken)) : .ok(taken))
    }

    /// `into_inner`: what is buffered flushed, then the writer, or the error with this writer.
    public func intoInner() throws(Panic) -> RustResult<Writer, IntoInnerError<BufWriter<Writer>>> {
        switch try flushBuf() {
        case .err(let error): return .err(IntoInnerError(self, error))
        case .ok: return .ok(intoParts().0)
        }
    }
}

/// The witness of `Write` of every `BufWriter`, which reaches its writer by the closures it holds.
public enum BufWriterWrite<Writer>: IoWriteWitness {
    public typealias Value = BufWriter<Writer>

    public static func write(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = writer.value
        if bytes.count < held.spare {
            held.buf.elements.append(contentsOf: bytes)
            return .ok(Swift.UInt(bytes.count))
        }
        return try held.straight(bytes, Swift.UInt(bytes.count)) { () throws(Panic) in
            try held.writeInner(held.innerPlace, bytes)
        }
    }

    public static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let held = writer.value
        if bytes.count < held.spare {
            held.buf.elements.append(contentsOf: bytes)
            return .ok(())
        }
        return try held.straight(bytes, ()) { () throws(Panic) in try held.writeAllInner(held.innerPlace, bytes) }
    }

    public static func flush(_ writer: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> {
        let held = writer.value
        if case .err(let error) = try held.flushBuf() { return .err(error) }
        return try held.flushInner(held.innerPlace)
    }

    /// `BufWriter::write_vectored`: by the writer's vectored write where it has one, the
    /// buffers buffered where they fit and written straight where they fill the buffer.
    public static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = writer.value
        if held.isWriteVectoredInner(held.inner) {
            var total = 0
            for buffer in buffers {
                total += buffer.count
                if total > held.spare && !held.buf.elements.isEmpty,
                    case .err(let error) = try held.flushBuf()
                {
                    return .err(error)
                }
                if total >= Swift.Int(held.buf.capacity) {
                    held.panicked = true
                    let result = try held.writeVectoredInner(held.innerPlace, buffers)
                    held.panicked = false
                    return result
                }
            }
            for buffer in buffers { held.buf.elements.append(contentsOf: buffer) }
            return .ok(Swift.UInt(total))
        }
        guard let first = buffers.firstIndex(where: { value in !value.isEmpty }) else { return .ok(0) }
        let buffer = buffers[first]
        if buffer.count > held.spare, case .err(let error) = try held.flushBuf() { return .err(error) }
        if buffer.count >= Swift.Int(held.buf.capacity) {
            held.panicked = true
            let result = try held.writeInner(held.innerPlace, buffer)
            held.panicked = false
            return result
        }
        held.buf.elements.append(contentsOf: buffer)
        var total = buffer.count
        for rest in buffers[(first + 1)...] {
            guard rest.count <= held.spare else { break }
            held.buf.elements.append(contentsOf: rest)
            total += rest.count
        }
        return .ok(Swift.UInt(total))
    }

    public static func isWriteVectored(_ writer: Value) -> Swift.Bool { true }
}

/// `Seek`: what is buffered flushed first.
public enum BufWriterSeek<Inner: IoSeekWitness>: IoSeekWitness {
    public typealias Value = BufWriter<Inner.Value>

    public static func seek(_ stream: MutRef<Value>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let held = stream.value
        if case .err(let error) = try held.flushBuf() { return .err(error) }
        return try Inner.seek(held.innerPlace, from)
    }
}

/// `WriterPanicked`: what a writer whose inner writer panicked still buffered.
public struct WriterPanicked {
    let buf: Vec<UInt8>

    init(_ buf: Vec<UInt8>) { self.buf = buf }

    public func intoInner() -> Vec<UInt8> { buf }

    public enum Display: DisplayWitness {
        public typealias Value = WriterPanicked

        public static func fmt(_ value: WriterPanicked, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Str("BufWriter inner writer panicked, what data remains unwritten is not known"))
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = WriterPanicked

        public static func fmt(_ value: WriterPanicked, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let counted = Array("\(value.buf.elements.count)/\(value.buf.capacity)".utf8)
            return try Formatter.debugStruct(
                formatter, Str("WriterPanicked"),
                [(Str("buffer"), DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str(bytes: counted[...])) })])
        }
    }
}

/// `IntoInnerError<W>`: the writer a flush failed in, and the error.
public struct IntoInnerError<Writer> {
    public let writer: Writer
    let failure: IoError

    init(_ writer: Writer, _ failure: IoError) {
        self.writer = writer
        self.failure = failure
    }

    public func error() -> IoError { failure }
    public func intoInner() -> Writer { writer }
    public func intoParts() -> (IoError, Writer) { (failure, writer) }

    /// `into_error` and `From<IntoInnerError<W>> for io::Error`: the error, the writer dropped.
    public func intoError<Glue: DropGlue>(_ dropWriter: Glue.Type) throws(Panic) -> IoError where Glue.Value == Writer {
        try Glue.drop(writer)
        return failure
    }

    /// `Display`: the error's.
    public enum Display: DisplayWitness {
        public typealias Value = IntoInnerError<Writer>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try IoError.Display.fmt(value.failure, formatter)
        }
    }
}

/// `From<IntoInnerError<W>> for io::Error`: the error, the writer dropped.
public enum IoErrorFromIntoInnerError<Glue: DropGlue>: FromWitness {
    public typealias Value = IoError
    public typealias Source = IntoInnerError<Glue.Value>

    public static func from(_ value: Source) throws(Panic) -> IoError { try value.intoError(Glue.self) }
}

/// The derived `Debug` of the tuple struct: the writer, then the error.
public enum IntoInnerErrorDebug<Inner: DebugWitness>: DebugWitness {
    public typealias Value = IntoInnerError<Inner.Value>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Formatter.debugTuple(
            formatter, Str("IntoInnerError"),
            [debugValue(value.writer, Inner.self), debugValue(value.failure, IoError.Debug.self)])
    }
}

/// `Debug`: the writer, and how much of the buffer is filled of its capacity.
public enum BufWriterDebug<Inner: DebugWitness>: DebugWitness {
    public typealias Value = BufWriter<Inner.Value>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let counted = Array("\(value.buf.elements.count)/\(value.buf.capacity)".utf8)
        return try Formatter.debugStruct(
            formatter, Str("BufWriter"),
            [
                (Str("writer"), debugValue(value.inner, Inner.self)),
                (Str("buffer"), DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str(bytes: counted[...])) }),
            ])
    }
}

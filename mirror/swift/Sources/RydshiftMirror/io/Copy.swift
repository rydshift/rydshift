/// `io::copy`, as `generic_copy` copies (`alloc/src/io/copy/generic.rs`): by the reader's buffer
/// where it holds one of `DEFAULT_BUF_SIZE` bytes or more and no smaller than the writer's, and by
/// the writer's otherwise. A byte slice and a deque are held in memory and always copy themselves;
/// a `BufReader` decides as it copies, by its capacity against the writer's priority.
extension IoReads {

    /// `stack_buffer_copy`: through a buffer of `DEFAULT_BUF_SIZE` bytes, uninitialized until a read
    /// initializes it, which each read then sees as the last one left it.
    public static func copy<Reading: IoReadWitness, Writing: IoWriteWitness>(
        _ reader: MutRef<Reading.Value>, _ reading: Reading.Type, _ writer: MutRef<Writing.Value>,
        _ writing: Writing.Type
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let chunk = Vec<UInt8>(
            elements: [UInt8](repeating: 0, count: defaultBufSize), growth: .bytes, cap: Swift.UInt(defaultBufSize))
        let cursor = ReadCursor(false)
        var copied: Swift.UInt64 = 0
        while true {
            switch try Reading.readBuf(reader, MutSlice(vector: chunk), cursor) {
            case .ok(let count):
                if count == 0 { return .ok(copied) }
                copied += Swift.UInt64(count)
                if case .err(let error) = try Writing.writeAll(writer, chunk.elements.prefix(Swift.Int(count))) {
                    return .err(error)
                }
            case .err(let error):
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
        }
    }

    /// A byte slice copies itself whole.
    public static func copySlice<Writing: IoWriteWitness>(
        _ reader: MutRef<ArraySlice<UInt8>>, _ writer: MutRef<Writing.Value>, _ writing: Writing.Type
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let bytes = reader.value
        switch try Writing.writeAll(writer, bytes) {
        case .ok:
            reader.value = bytes.suffix(0)
            return .ok(Swift.UInt64(bytes.count))
        case .err(let error): return .err(error)
        }
    }

    /// A deque copies its two runs whole by one `write_all_vectored`, then empties.
    public static func copyDeque<Writing: IoWriteWitness>(
        _ deque: VecDeque<UInt8>, _ writer: MutRef<Writing.Value>, _ writing: Writing.Type
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let length = deque.count
        let (front, back) = deque.asSlices()
        var runs = [front, back]
        let buffers = MutSlice(array: MutRef(get: { runs }, set: { value in runs = value }))
        if case .err(let error) = try Writing.writeAllVectored(writer, buffers) { return .err(error) }
        try deque.clear()
        return .ok(Swift.UInt64(length))
    }

    /// A vector of bytes has the reader read to its end into it.
    public static func copyToVec<Reading: IoReadWitness>(
        _ reader: MutRef<Reading.Value>, _ reading: Reading.Type, _ vec: Vec<UInt8>
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        switch try Reading.readToEnd(reader, vec) {
        case .ok(let count): return .ok(Swift.UInt64(count))
        case .err(let error): return .err(error)
        }
    }

    /// A `BufWriter` of `DEFAULT_BUF_SIZE` bytes or more has the reader read into its spare room,
    /// flushing it where less than that is spare; a smaller one copies through a stack buffer. The
    /// room's bytes are kept as Rust's vector keeps them: uninitialized until a read initializes
    /// them, then as reads and flushes left them.
    public static func copyToBufWriter<Reading: IoReadWitness, Writer>(
        _ reader: MutRef<Reading.Value>, _ reading: Reading.Type, _ writer: BufWriter<Writer>
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let capacity = Swift.Int(writer.buf.capacity)
        guard capacity >= defaultBufSize else {
            return try copy(reader, reading, MutRef.of(writer), BufWriterWrite<Writer>.self)
        }
        var memory = [UInt8](repeating: 0, count: capacity)
        memory.replaceSubrange(0..<writer.buf.elements.count, with: writer.buf.elements)
        // Whether the spare room is initialized, as a read that gave bytes left it.
        var initialized = false
        var copied: Swift.UInt64 = 0
        while true {
            let filled = writer.buf.elements.count
            if capacity - filled >= defaultBufSize {
                let spare = MutSlice(array: MutRef(get: { memory }, set: { value in memory = value })).window(filled..<capacity)
                let cursor = ReadCursor(initialized)
                switch try Reading.readBuf(reader, spare, cursor) {
                case .ok(let count):
                    if count == 0 { return .ok(copied) }
                    initialized = cursor.initialized
                    copied += Swift.UInt64(count)
                    writer.buf.elements.append(contentsOf: memory[filled..<(filled + Swift.Int(count))])
                case .err(let error):
                    if IoError.kind(error) == "Interrupted" { continue }
                    return .err(error)
                }
            } else {
                let flushed = try writer.flushBuf()
                memory.replaceSubrange(0..<writer.buf.elements.count, with: writer.buf.elements)
                if case .err(let error) = flushed { return .err(error) }
            }
        }
    }

    /// A `BufReader` copies through its buffer where it holds `DEFAULT_BUF_SIZE` bytes or more and
    /// no fewer than the writer's priority: each read of nothing fills it, and what it holds is
    /// written whole and discarded; otherwise the writer copies.
    public static func copyFromBufReader<Inner: IoReadWitness, Copying: CopyWriter>(
        _ reader: MutRef<BufReader<Inner.Value>>, _ inner: Inner.Type, _ writer: MutRef<Copying.Writing.Value>,
        _ copying: Copying.Type
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let held = reader.value
        let priority = held.buf.count
        guard priority >= defaultBufSize && priority >= Copying.priority(writer.value) else {
            return try Copying.copyFrom(writer, reader, BufReaderRead<Inner>.self)
        }
        var copied: Swift.UInt64 = 0
        while true {
            let empty = MutSlice(array: MutRef(get: { [UInt8]() }, set: { _ in }))
            if case .err(let error) = try BufReaderRead<Inner>.read(reader, empty) {
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
            let ahead = held.buffer()
            if ahead.isEmpty { return .ok(copied) }
            if case .err(let error) = try Copying.Writing.writeAll(writer, ahead) { return .err(error) }
            copied += Swift.UInt64(ahead.count)
            held.discardBuffer()
        }
    }
}

/// How a writer copies, where a `BufReader` asks: its priority, and its own copy.
public protocol CopyWriter {
    associatedtype Writing: IoWriteWitness
    static func priority(_ writer: Writing.Value) -> Swift.Int
    static func copyFrom<Reading: IoReadWitness>(
        _ writer: MutRef<Writing.Value>, _ reader: MutRef<Reading.Value>, _ reading: Reading.Type
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError>
}

/// A writer that holds no buffer: copied to through a stack buffer.
public enum UnbufferedCopy<Writing: IoWriteWitness>: CopyWriter {
    public static func priority(_ writer: Writing.Value) -> Swift.Int { 0 }

    public static func copyFrom<Reading: IoReadWitness>(
        _ writer: MutRef<Writing.Value>, _ reader: MutRef<Reading.Value>, _ reading: Reading.Type
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try IoReads.copy(reader, reading, writer, Writing.self)
    }
}

/// A vector of bytes, whose priority is its spare room.
public enum VecCopy: CopyWriter {
    public typealias Writing = VecWrite

    public static func priority(_ writer: Vec<UInt8>) -> Swift.Int {
        Swift.Int(writer.capacity) - writer.elements.count
    }

    public static func copyFrom<Reading: IoReadWitness>(
        _ writer: MutRef<Vec<UInt8>>, _ reader: MutRef<Reading.Value>, _ reading: Reading.Type
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try IoReads.copyToVec(reader, reading, writer.value)
    }
}

/// A `BufWriter`, whose priority is its capacity.
public enum BufWriterCopy<Writer>: CopyWriter {
    public typealias Writing = BufWriterWrite<Writer>

    public static func priority(_ writer: BufWriter<Writer>) -> Swift.Int { Swift.Int(writer.buf.capacity) }

    public static func copyFrom<Reading: IoReadWitness>(
        _ writer: MutRef<BufWriter<Writer>>, _ reader: MutRef<Reading.Value>, _ reading: Reading.Type
    ) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try IoReads.copyToBufWriter(reader, reading, writer.value)
    }
}

/// A `BufReader`'s buffer, which a view of it as a reader of a trait object shares.
final class ReadAhead {
    var buf: [UInt8]
    /// The bytes read ahead and not yet consumed are `buf[pos..<filled]`.
    var pos = 0
    var filled = 0
    /// Whether a read has initialized the whole buffer.
    var initialized = false

    init(_ buf: [UInt8]) { self.buf = buf }
}

/// `io::BufReader<R>`: a reader read through a buffer of its own, as Rust's reads it. The buffer is
/// one array the reader keeps for its life, and whether it is initialized is kept as Rust keeps it,
/// so a reader of the program's sees zeros or what an earlier fill left in it, as it does in Rust.
public final class BufReader<Reader> {
    public var inner: Reader
    private var ahead: ReadAhead

    var buf: [UInt8] {
        get { ahead.buf }
        _modify { yield &ahead.buf }
    }
    var pos: Swift.Int {
        get { ahead.pos }
        set { ahead.pos = newValue }
    }
    var filled: Swift.Int {
        get { ahead.filled }
        set { ahead.filled = newValue }
    }
    var initialized: Swift.Bool {
        get { ahead.initialized }
        set { ahead.initialized = newValue }
    }

    private init(_ inner: Reader, _ ahead: ReadAhead) {
        self.inner = inner
        self.ahead = ahead
    }

    /// The reader unsized: of `object`, a trait object made of what this one reads, through the
    /// buffer the two share.
    public func around<Object>(_ object: Object) -> BufReader<Object> { BufReader<Object>(object, ahead) }

    public static func new(_ inner: Reader) -> BufReader<Reader> { withCapacity(8 * 1024, inner) }

    public static func withCapacity(_ capacity: Swift.UInt, _ inner: Reader) -> BufReader<Reader> {
        BufReader(inner, ReadAhead([UInt8](repeating: 0, count: Swift.Int(capacity))))
    }

    public func getRef() -> Reader { inner }
    public func intoInner() -> Reader { inner }

    /// `get_mut` of a reader of what is no object: the place of what it holds.
    public func getMut() -> MutRef<Reader> { MutRef(get: { self.inner }, set: { value in self.inner = value }) }

    /// What is read ahead and not yet consumed.
    public func buffer() -> ArraySlice<UInt8> { buf[pos..<filled] }
    public func capacity() -> Swift.UInt { Swift.UInt(buf.count) }

    func discardBuffer() {
        pos = 0
        filled = 0
    }

    func consumed(_ amount: Swift.UInt) {
        pos = Swift.min(pos + Swift.Int(clamping: amount), filled)
    }

    var innerPlace: MutRef<Reader> { MutRef(get: { self.inner }, set: { value in self.inner = value }) }

    /// `Buffer::fill_buf`: where every byte read ahead is consumed, the buffer read into again.
    func fill<Reading: IoReadWitness>(_ reading: Reading.Type) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError>
    where Reading.Value == Reader {
        if pos >= filled {
            var held = buf
            let cursor = ReadCursor(initialized)
            let read = try Reading.readBuf(
                innerPlace, MutSlice(array: MutRef(get: { held }, set: { value in held = value })), cursor)
            buf = held
            pos = 0
            initialized = cursor.initialized
            switch read {
            case .ok(let count): filled = Swift.Int(count)
            case .err(let error):
                filled = 0
                return .err(error)
            }
        }
        return .ok(buffer())
    }

    /// `peek`: the next `count` bytes, read until the buffer holds them, what is read ahead moved
    /// to the buffer's start before each read, as `Buffer::read_more` reads; what it holds once
    /// the reader gives nothing more.
    public func peek<Reading: IoReadWitness>(_ count: Swift.UInt, _ reading: Reading.Type) throws(Panic)
        -> RustResult<ArraySlice<UInt8>, IoError>
    where Reading.Value == Reader {
        guard count <= Swift.UInt(buf.count) else {
            try Panics.raise("assertion failed: n <= self.capacity()", at: StdLocations.current.text.bufReaderPeekCapacity)
        }
        let wanted = Swift.Int(count)
        while wanted > filled - pos {
            if pos > 0 {
                buf.replaceSubrange(0..<(filled - pos), with: buf[pos..<filled])
                filled -= pos
                pos = 0
            }
            var held = buf
            let cursor = ReadCursor(initialized)
            let read = try Reading.readBuf(
                innerPlace, MutSlice(array: MutRef(get: { held }, set: { value in held = value })).window(filled..<held.count), cursor)
            buf = held
            switch read {
            case .err(let error): return .err(error)
            case .ok(let count):
                filled += Swift.Int(count)
                initialized = cursor.initialized
                if count == 0 { return .ok(buffer()) }
            }
        }
        return .ok(buf[pos..<(pos + wanted)])
    }

    /// `mem::replace` of the reader a `&mut` is, and an assignment through one.
    public func replace(with other: BufReader<Reader>) -> BufReader<Reader> {
        let old = BufReader(inner, ahead)
        (inner, ahead) = (other.inner, other.ahead)
        return old
    }

    /// `mem::swap` of two readers.
    public func swap(with other: BufReader<Reader>) {
        if self === other { return }
        Swift.swap(&inner, &other.inner)
        Swift.swap(&ahead, &other.ahead)
    }

    /// `seek_relative`: within what is read ahead, moved there; past it, a seek of the inner reader.
    public func seekRelative<Seeking: IoSeekWitness>(_ offset: Swift.Int64, _ seeking: Seeking.Type) throws(Panic)
        -> RustResult<(), IoError>
    where Seeking.Value == Reader {
        if offset < 0 {
            if Swift.Int64(pos) >= -offset {
                pos -= Swift.Int(-offset)
                return .ok(())
            }
        } else if Swift.Int64(pos) + offset <= Swift.Int64(filled) {
            consumed(Swift.UInt(offset))
            return .ok(())
        }
        switch try BufReaderSeek<Seeking>.seek(MutRef(get: { self }, set: { _ in }), .Current(offset)) {
        case .ok: return .ok(())
        case .err(let error): return .err(error)
        }
    }
}

/// `Read`: read through the buffer, but for a read past its capacity while it holds nothing,
/// which reads the inner reader straight.
public enum BufReaderRead<Inner: IoReadWitness>: IoReadWitness {
    public typealias Value = BufReader<Inner.Value>

    /// Past the capacity while nothing is read ahead, the inner reader's straight; otherwise what
    /// is read ahead, appended to the cursor, which stays as initialized as it was.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = reader.value
        if held.pos == held.filled && buf.count >= held.buf.count {
            held.discardBuffer()
            return try Inner.readBuf(held.innerPlace, buf, cursor)
        }
        return try read(reader, buf)
    }

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = reader.value
        if held.pos == held.filled && buf.count >= held.buf.count {
            held.discardBuffer()
            return try Inner.read(held.innerPlace, buf)
        }
        switch try held.fill(Inner.self) {
        case .err(let error): return .err(error)
        case .ok(let ahead):
            let count = Swift.min(ahead.count, buf.count)
            for (index, byte) in ahead.prefix(count).enumerated() { buf[index] = byte }
            held.consumed(Swift.UInt(count))
            return .ok(Swift.UInt(count))
        }
    }

    /// Past the capacity while nothing is read ahead, the inner reader's straight; otherwise what
    /// is read ahead, read as a byte slice reads into each buffer in turn.
    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = reader.value
        let total = (0..<buffers.count).reduce(0) { value, other in value + buffers[other].count }
        if held.pos == held.filled && total >= held.buf.count {
            held.discardBuffer()
            return try Inner.readVectored(held.innerPlace, buffers)
        }
        switch try held.fill(Inner.self) {
        case .err(let error): return .err(error)
        case .ok(let ahead):
            var rest = ahead
            let place = MutRef(get: { rest }, set: { value in rest = value })
            guard case .ok(let read) = try SliceRead.readVectored(place, buffers) else { return .ok(0) }
            held.consumed(read)
            return .ok(read)
        }
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool { Inner.isReadVectored(reader.inner) }

    public static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let held = reader.value
        if held.filled - held.pos >= buf.count {
            for index in 0..<buf.count { buf[index] = held.buf[held.pos + index] }
            held.pos += buf.count
            return .ok(())
        }
        return try IoReads.defaultReadExact(Self.self, reader, buf)
    }

    /// What is read ahead, then everything the inner reader gives.
    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = reader.value
        let ahead = held.buffer()
        try buf.extendFromSlice(ahead, Copied<UInt8>.self)
        held.discardBuffer()
        switch try Inner.readToEnd(held.innerPlace, buf) {
        case .ok(let count): return .ok(Swift.UInt(ahead.count) + count)
        case .err(let error): return .err(error)
        }
    }

    public static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        if buf.len == 0 {
            return try IoReads.appendToString(buf) { (bytes: Vec<UInt8>) throws(Panic) in try readToEnd(reader, bytes) }
        }
        let bytes = Vec<UInt8>(growth: .bytes)
        if case .err(let error) = try readToEnd(reader, bytes) { return .err(error) }
        if Str.utf8Error(bytes.elements[...]) != nil { return .err(IoError.invalidUtf8) }
        try buf.pushStr(Str(bytes: bytes.elements[...]))
        return .ok(bytes.len)
    }
}

public enum BufReaderBufRead<Inner: IoReadWitness>: IoBufReadWitness {
    public typealias Value = BufReader<Inner.Value>
    public typealias Bound0 = BufReaderRead<Inner>

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        try reader.value.fill(Inner.self)
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        reader.value.consumed(amount)
    }
}

/// `Seek`: a seek from where it stands counts back what is read ahead, and every seek forgets it.
public enum BufReaderSeek<Inner: IoSeekWitness>: IoSeekWitness {
    public typealias Value = BufReader<Inner.Value>

    public static func seek(_ stream: MutRef<Value>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let held = stream.value
        let result: RustResult<Swift.UInt64, IoError>
        if case .Current(let offset) = from {
            let remainder = Swift.Int64(held.filled - held.pos)
            let (shifted, overflow) = offset.subtractingReportingOverflow(remainder)
            if !overflow {
                result = try Inner.seek(held.innerPlace, .Current(shifted))
            } else {
                if case .err(let error) = try Inner.seek(held.innerPlace, .Current(-remainder)) { return .err(error) }
                held.discardBuffer()
                result = try Inner.seek(held.innerPlace, .Current(offset))
            }
        } else {
            result = try Inner.seek(held.innerPlace, from)
        }
        if case .err = result { return result }
        held.discardBuffer()
        return result
    }

    public static func streamPosition(_ stream: MutRef<Value>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let held = stream.value
        let remainder = Swift.UInt64(held.filled - held.pos)
        switch try Inner.streamPosition(held.innerPlace) {
        case .err(let error): return .err(error)
        case .ok(let position):
            guard position >= remainder else {
                try Panics.raise(
                    "overflow when subtracting remaining buffer size from inner stream position",
                    at: StdLocations.current.text.bufReaderStreamPosition)
            }
            return .ok(position - remainder)
        }
    }

    public static func seekRelative(_ stream: MutRef<Value>, _ offset: Swift.Int64) throws(Panic)
        -> RustResult<(), IoError>
    {
        try stream.value.seekRelative(offset, Inner.self)
    }
}

/// `Debug`: the reader, and how much of the buffer is read ahead of its capacity.
public enum BufReaderDebug<Inner: DebugWitness>: DebugWitness {
    public typealias Value = BufReader<Inner.Value>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let counted = Array("\(value.filled - value.pos)/\(value.buf.count)".utf8)
        return try Formatter.debugStruct(
            formatter, Str("BufReader"),
            [
                (Str("reader"), debugValue(value.inner, Inner.self)),
                (Str("buffer"), DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str(bytes: counted[...])) }),
            ])
    }
}

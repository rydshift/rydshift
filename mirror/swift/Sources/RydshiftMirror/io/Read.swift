/// The witness of an impl of `io::Read`. Its `read_exact`, `read_to_end` and `read_to_string`
/// are Rust's defaults, made of its `read`.
public protocol IoReadWitness {
    associatedtype Value
    static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    /// `read_buf`, into `buf`, which `cursor` says is initialized or not, as Rust's cursor says of
    /// the buffer it lends; it leaves `cursor` as the read leaves the buffer.
    static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    /// `read_vectored`, into the buffers each an `IoSliceMut` views.
    static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    static func isReadVectored(_ reader: Value) -> Swift.Bool
    static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
}

/// What `read_buf`'s `BorrowedCursor` says of the buffer it lends: whether every byte of it is
/// initialized, which Rust's default `read_buf` makes it, with zeros, before it reads.
public final class ReadCursor {
    public var initialized: Swift.Bool

    public init(_ initialized: Swift.Bool) {
        self.initialized = initialized
    }
}

extension IoReadWitness {
    /// `default_read_buf`: the buffer zeroed where it is not initialized, then read into.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        if !cursor.initialized {
            for index in 0..<buf.count { buf[index] = 0 }
            cursor.initialized = true
        }
        let read = try read(reader, buf)
        // A count past the buffer fails the cursor's `advance_checked`.
        if case .ok(let count) = read, count > Swift.UInt(buf.count) {
            try Panics.raise("assertion failed: n <= init_unfilled", at: StdLocations.current.text.ioReadBufAdvance)
        }
        return read
    }

    public static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try IoReads.defaultReadExact(Self.self, reader, buf)
    }

    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try IoReads.defaultReadToEnd(Self.self, reader, buf, sizeHint: nil)
    }

    public static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try IoReads.appendToString(buf) { (bytes: Vec<UInt8>) throws(Panic) in
            try IoReads.defaultReadToEnd(Self.self, reader, bytes, sizeHint: nil)
        }
    }
}

/// The witness of an impl of `io::BufRead`. Its `read_until`, `skip_until` and `read_line` are
/// Rust's defaults, made of its `fill_buf` and its `consume`.
public protocol IoBufReadWitness {
    associatedtype Value
    /// The impl of `Read`, `BufRead`'s supertrait.
    associatedtype Bound0: IoReadWitness where Bound0.Value == Value
    static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError>
    static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic)
    static func readUntil(_ reader: MutRef<Value>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    static func skipUntil(_ reader: MutRef<Value>, _ byte: UInt8) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    static func readLine(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
}

extension IoBufReadWitness {
    /// What the reader buffers, up to and with `byte`.
    public static func readUntil(_ reader: MutRef<Value>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        var read: Swift.UInt = 0
        while true {
            let available: ArraySlice<UInt8>
            switch try fillBuf(reader) {
            case .ok(let bytes): available = bytes
            case .err(let error):
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
            let found = available.firstIndex(of: byte)
            let used = found.map { value in value - available.startIndex + 1 } ?? available.count
            try buf.reserve(Swift.UInt(used))
            buf.elements.append(contentsOf: available.prefix(used))
            try consume(reader, Swift.UInt(used))
            read += Swift.UInt(used)
            if found != nil || used == 0 { return .ok(read) }
        }
    }

    public static func skipUntil(_ reader: MutRef<Value>, _ byte: UInt8) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        var read: Swift.UInt = 0
        while true {
            let available: ArraySlice<UInt8>
            switch try fillBuf(reader) {
            case .ok(let bytes): available = bytes
            case .err(let error):
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
            let found = available.firstIndex(of: byte)
            let used = found.map { value in value - available.startIndex + 1 } ?? available.count
            try consume(reader, Swift.UInt(used))
            read += Swift.UInt(used)
            if found != nil || used == 0 { return .ok(read) }
        }
    }

    /// `read_until` a newline, appended where it is UTF-8.
    public static func readLine(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try IoReads.appendToString(buf) { (bytes: Vec<UInt8>) throws(Panic) in
            try readUntil(reader, 0x0a, bytes)
        }
    }
}

/// `io::SeekFrom`.
public enum SeekFrom {
    case Start(Swift.UInt64)
    case End(Swift.Int64)
    case Current(Swift.Int64)

    /// Which variant it is, and what each holds, which a pattern reads once it matched one.
    public var isStart: Swift.Bool {
        if case .Start = self { return true }
        return false
    }

    public var isEnd: Swift.Bool {
        if case .End = self { return true }
        return false
    }

    public var isCurrent: Swift.Bool {
        if case .Current = self { return true }
        return false
    }

    public var startValue: Swift.UInt64 {
        get {
            if case .Start(let offset) = self { return offset }
            fatalError("rydshift: the offset of a `Start` read from another variant")
        }
        set { self = .Start(newValue) }
    }

    public var endValue: Swift.Int64 {
        get {
            if case .End(let offset) = self { return offset }
            fatalError("rydshift: the offset of an `End` read from another variant")
        }
        set { self = .End(newValue) }
    }

    public var currentValue: Swift.Int64 {
        get {
            if case .Current(let offset) = self { return offset }
            fatalError("rydshift: the offset of a `Current` read from another variant")
        }
        set { self = .Current(newValue) }
    }
}

/// The witness of an impl of `io::Seek`. Its `rewind`, `stream_position` and `seek_relative`
/// are Rust's defaults, made of its `seek`.
public protocol IoSeekWitness {
    associatedtype Value
    static func seek(_ stream: MutRef<Value>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError>
    static func rewind(_ stream: MutRef<Value>) throws(Panic) -> RustResult<(), IoError>
    static func streamPosition(_ stream: MutRef<Value>) throws(Panic) -> RustResult<Swift.UInt64, IoError>
    static func seekRelative(_ stream: MutRef<Value>, _ offset: Swift.Int64) throws(Panic)
        -> RustResult<(), IoError>
}

extension IoSeekWitness {
    public static func rewind(_ stream: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> {
        switch try seek(stream, .Start(0)) {
        case .ok: return .ok(())
        case .err(let error): return .err(error)
        }
    }

    public static func streamPosition(_ stream: MutRef<Value>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try seek(stream, .Current(0))
    }

    public static func seekRelative(_ stream: MutRef<Value>, _ offset: Swift.Int64) throws(Panic)
        -> RustResult<(), IoError>
    {
        switch try seek(stream, .Current(offset)) {
        case .ok: return .ok(())
        case .err(let error): return .err(error)
        }
    }
}

extension IoError {
    /// `Error::READ_EXACT_EOF` and `Error::INVALID_UTF8`.
    static let readExactEof = IoError(kind: "UnexpectedEof", message: "failed to fill whole buffer")
    static let invalidUtf8 = IoError(kind: "InvalidData", message: "stream did not contain valid UTF-8")
}

/// What the defaults of reading are made of.
public enum IoReads {
    static let defaultBufSize = 8 * 1024
    static let probeSize = 32

    /// A read of up to 32 bytes into a buffer of its own, appended to `buf`.
    /// `Read`'s default `read_exact`: reads until the slice is full, `Interrupted` tried again; a
    /// count past what is left fails its slice.
    public static func defaultReadExact<Reading: IoReadWitness>(
        _ reading: Reading.Type, _ reader: MutRef<Reading.Value>, _ buf: MutSlice<UInt8>
    ) throws(Panic) -> RustResult<(), IoError> {
        var rest = buf
        while rest.count > 0 {
            switch try Reading.read(reader, rest) {
            case .ok(let count):
                if count == 0 { return .err(IoError.readExactEof) }
                guard count <= Swift.UInt(rest.count) else {
                    try Panics.raise(
                        "range start index \(count) out of range for slice of length \(rest.count)",
                        at: StdLocations.current.text.ioReadExactSlice)
                }
                rest = rest.rest(Swift.Int(count), 0)
            case .err(let error):
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
        }
        return .ok(())
    }

    static func smallProbeRead<Reading: IoReadWitness>(
        _ reading: Reading.Type, _ reader: MutRef<Reading.Value>, _ buf: Vec<UInt8>
    ) throws(Panic) -> RustResult<Swift.UInt, IoError> {
        let probe = Vec<UInt8>(elements: [UInt8](repeating: 0, count: probeSize), growth: .bytes, cap: Swift.UInt(probeSize))
        while true {
            switch try Reading.read(reader, MutSlice(vector: probe)) {
            case .ok(let count):
                guard count <= Swift.UInt(probeSize) else {
                    try Panics.raise(
                        "range end index \(count) out of range for slice of length \(probeSize)",
                        at: StdLocations.current.text.ioReadProbe)
                }
                try buf.reserve(count)
                buf.elements.append(contentsOf: probe.elements.prefix(Swift.Int(count)))
                return .ok(count)
            case .err(let error):
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
        }
    }

    /// `Read`'s default `read_to_end`: every byte left, read into the vector's spare room, which
    /// grows as Rust's does, probing with small reads where the vector has little room, and
    /// reading more at a time as long reads fill it. The spare room's initialized bytes are kept as
    /// a read left them, so the next read into them sees them as it does in Rust.
    public static func defaultReadToEnd<Reading: IoReadWitness>(
        _ reading: Reading.Type, _ reader: MutRef<Reading.Value>, _ buf: Vec<UInt8>, sizeHint: Swift.Int?
    ) throws(Panic) -> RustResult<Swift.UInt, IoError> {
        let startLen = buf.elements.count
        let startCap = buf.capacity
        var maxReadSize =
            sizeHint.map { value in ((value + 1024 + defaultBufSize - 1) / defaultBufSize) * defaultBufSize }
            ?? defaultBufSize
        // The spare room's bytes past the length up to `init_until`.
        var initialized: [UInt8] = []
        let spareRoom = { () -> Swift.Int in Swift.Int(buf.capacity) - buf.elements.count }
        if (sizeHint == nil || sizeHint == 0) && spareRoom() < probeSize {
            switch try smallProbeRead(reading, reader, buf) {
            case .ok(let count): if count == 0 { return .ok(0) }
            case .err(let error): return .err(error)
            }
        }
        while true {
            if spareRoom() < probeSize && buf.capacity == startCap {
                switch try smallProbeRead(reading, reader, buf) {
                case .ok(let count):
                    if count == 0 { return .ok(Swift.UInt(buf.elements.count - startLen)) }
                case .err(let error): return .err(error)
                }
                initialized = []
                continue
            }
            if spareRoom() < probeSize {
                try buf.reserve(Swift.UInt(probeSize))
                initialized = []
            }
            let bufLen = initialized.count > probeSize ? initialized.count : Swift.min(maxReadSize, spareRoom())
            let wasInit = initialized.count >= bufLen
            let spare = Vec<UInt8>(
                elements: wasInit ? Array(initialized.prefix(bufLen)) : [UInt8](repeating: 0, count: bufLen),
                growth: .bytes, cap: Swift.UInt(bufLen))
            let cursor = ReadCursor(wasInit)
            var result = try Reading.readBuf(reader, MutSlice(vector: spare), cursor)
            while interrupted(result) {
                result = try Reading.readBuf(reader, MutSlice(vector: spare), cursor)
            }
            var bytesRead = 0
            if case .ok(let count) = result { bytesRead = Swift.Int(count) }
            let isInit = cursor.initialized
            initialized = isInit ? Array(spare.elements.dropFirst(bytesRead)) : Array(initialized.dropFirst(bytesRead))
            buf.elements.append(contentsOf: spare.elements.prefix(bytesRead))
            if case .err(let error) = result { return .err(error) }
            if bytesRead == 0 { return .ok(Swift.UInt(buf.elements.count - startLen)) }
            if sizeHint == nil {
                if !isInit {
                    maxReadSize = Swift.Int.max
                } else if bytesRead == maxReadSize {
                    maxReadSize = maxReadSize.multipliedReportingOverflow(by: 2).overflow ? Swift.Int.max : maxReadSize * 2
                }
            }
        }
    }

    /// Whether `result` is an `Interrupted` error, which a read tries again.
    static func interrupted<Read>(_ result: RustResult<Read, IoError>) -> Swift.Bool {
        if case .err(let error) = result { return IoError.kind(error) == "Interrupted" }
        return false
    }

    /// Bytes appended to the string `buf` by `fill`, kept where they are UTF-8 and cut off with an
    /// `INVALID_UTF8` error otherwise, as `append_to_string` does: the error `fill` gives first,
    /// and the capacity the bytes grew the string's buffer to either way.
    public static func appendToString(
        _ buf: RustString, _ fill: (Vec<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    ) throws(Panic) -> RustResult<Swift.UInt, IoError> {
        let bytes = buf.intoBytes()
        let start = bytes.elements.count
        let filled = try fill(bytes)
        if Str.utf8Error(bytes.elements[start...]) != nil {
            bytes.elements.removeSubrange(start...)
            buf.bytes = bytes.elements
            buf.cap = bytes.cap
            if case .ok = filled { return .err(IoError.invalidUtf8) }
            return filled
        }
        buf.bytes = bytes.elements
        buf.cap = bytes.cap
        return filled
    }
}

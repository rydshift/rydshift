// `io::empty`, `io::repeat` and `io::sink`, with their witnesses of `Read`, `BufRead`, `Seek`
// and `Write`.

/// `io::Empty`, `io::Repeat` and `io::Sink`.
public struct IoEmpty {
    public init() {}
}

public struct IoRepeat {
    public let byte: UInt8

    public init(_ byte: UInt8) { self.byte = byte }
}

public struct IoSink {
    public init() {}
}

public enum EmptyRead: IoReadWitness, IoBufReadWitness, IoSeekWitness {
    public typealias Bound0 = EmptyRead
    public typealias Value = IoEmpty

    /// Read into the cursor as it is, which stays as initialized as it was.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try read(reader, buf)
    }

    public static func read(_ reader: MutRef<IoEmpty>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .ok(0)
    }

    public static func readVectored(_ reader: MutRef<IoEmpty>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .ok(0)
    }

    public static func readExact(_ reader: MutRef<IoEmpty>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        buf.count == 0 ? .ok(()) : .err(IoError.readExactEof)
    }

    public static func readToEnd(_ reader: MutRef<IoEmpty>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .ok(0)
    }

    public static func readToString(_ reader: MutRef<IoEmpty>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .ok(0)
    }

    public static func fillBuf(_ reader: MutRef<IoEmpty>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        .ok([])
    }

    public static func consume(_ reader: MutRef<IoEmpty>, _ amount: Swift.UInt) throws(Panic) {}

    public static func seek(_ stream: MutRef<IoEmpty>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        .ok(0)
    }
}

public enum RepeatRead: IoReadWitness {
    public typealias Value = IoRepeat

    /// Read into the cursor as it is, which stays as initialized as it was.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try read(reader, buf)
    }

    public static func read(_ reader: MutRef<IoRepeat>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        for index in 0..<buf.count { buf[index] = reader.value.byte }
        return .ok(Swift.UInt(buf.count))
    }

    /// Every buffer filled.
    public static func readVectored(_ reader: MutRef<IoRepeat>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        var read: Swift.UInt = 0
        for index in 0..<buffers.count {
            if case .ok(let count) = try self.read(reader, buffers[index]) { read += count }
        }
        return .ok(read)
    }

    public static func isReadVectored(_ reader: IoRepeat) -> Swift.Bool { true }

    public static func readExact(_ reader: MutRef<IoRepeat>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        for index in 0..<buf.count { buf[index] = reader.value.byte }
        return .ok(())
    }

    public static func readToEnd(_ reader: MutRef<IoRepeat>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .err(IoError.fromKind("OutOfMemory"))
    }

    public static func readToString(_ reader: MutRef<IoRepeat>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .err(IoError.fromKind("OutOfMemory"))
    }
}

/// `Write` of `io::Sink` and `io::Empty`: every byte taken, none kept, and nothing formatted.
public enum SinkWrite<Taking>: IoWriteWitness {
    public typealias Value = Taking

    public static func write(_ writer: MutRef<Taking>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .ok(Swift.UInt(bytes.count))
    }

    public static func writeVectored(_ writer: MutRef<Taking>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .ok(Swift.UInt(IoSlices.total(buffers)))
    }

    public static func isWriteVectored(_ writer: Taking) -> Swift.Bool { true }

    public static func writeAll(_ writer: MutRef<Taking>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        .ok(())
    }

    public static func writeAllVectored(_ writer: MutRef<Taking>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        .ok(())
    }

    public static func writeFmt(_ writer: MutRef<Taking>, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        .ok(())
    }

    public static func flush(_ writer: MutRef<Taking>) throws(Panic) -> RustResult<(), IoError> { .ok(()) }
}

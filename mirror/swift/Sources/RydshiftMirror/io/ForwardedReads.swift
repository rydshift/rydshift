/// Rust's impls of `Read`, `BufRead` and `Seek` for `&mut R` and `Box<R>`: every method, defaults
/// included, forwarded to what they reach, so an override of the reader's is kept.

extension Box {
    /// The place of what the box holds.
    static func place(_ boxed: MutRef<Box<Subject>>) -> MutRef<Subject> {
        let held = boxed.value
        return MutRef(get: { held.value }, set: { (value: Subject) in held.value = value })
    }
}

public enum MutRefIoRead<Held: IoReadWitness>: IoReadWitness {
    public typealias Value = MutRef<Held.Value>

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.read(reader.value, buf)
    }

    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readBuf(reader.value, buf, cursor)
    }

    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readVectored(reader.value, buffers)
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool { Held.isReadVectored(reader.value) }

    public static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Held.readExact(reader.value, buf)
    }

    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readToEnd(reader.value, buf)
    }

    public static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readToString(reader.value, buf)
    }
}

public enum BoxIoRead<Held: IoReadWitness>: IoReadWitness {
    public typealias Value = Box<Held.Value>

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.read(Box.place(reader), buf)
    }

    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readBuf(Box.place(reader), buf, cursor)
    }

    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readVectored(Box.place(reader), buffers)
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool { Held.isReadVectored(reader.value) }

    public static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Held.readExact(Box.place(reader), buf)
    }

    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readToEnd(Box.place(reader), buf)
    }

    public static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readToString(Box.place(reader), buf)
    }
}

public enum MutRefBufRead<Held: IoBufReadWitness>: IoBufReadWitness {
    public typealias Value = MutRef<Held.Value>
    public typealias Bound0 = MutRefIoRead<Held.Bound0>

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        try Held.fillBuf(reader.value)
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        try Held.consume(reader.value, amount)
    }

    public static func readUntil(_ reader: MutRef<Value>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readUntil(reader.value, byte, buf)
    }

    public static func skipUntil(_ reader: MutRef<Value>, _ byte: UInt8) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.skipUntil(reader.value, byte)
    }

    public static func readLine(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readLine(reader.value, buf)
    }
}

public enum BoxBufRead<Held: IoBufReadWitness>: IoBufReadWitness {
    public typealias Value = Box<Held.Value>
    public typealias Bound0 = BoxIoRead<Held.Bound0>

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        try Held.fillBuf(Box.place(reader))
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        try Held.consume(Box.place(reader), amount)
    }

    public static func readUntil(_ reader: MutRef<Value>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readUntil(Box.place(reader), byte, buf)
    }

    public static func skipUntil(_ reader: MutRef<Value>, _ byte: UInt8) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.skipUntil(Box.place(reader), byte)
    }

    public static func readLine(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Held.readLine(Box.place(reader), buf)
    }
}

public enum MutRefSeek<Held: IoSeekWitness>: IoSeekWitness {
    public typealias Value = MutRef<Held.Value>

    public static func seek(_ stream: MutRef<Value>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try Held.seek(stream.value, from)
    }

    public static func rewind(_ stream: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> {
        try Held.rewind(stream.value)
    }

    public static func streamPosition(_ stream: MutRef<Value>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try Held.streamPosition(stream.value)
    }

    public static func seekRelative(_ stream: MutRef<Value>, _ offset: Swift.Int64) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Held.seekRelative(stream.value, offset)
    }
}

public enum BoxSeek<Held: IoSeekWitness>: IoSeekWitness {
    public typealias Value = Box<Held.Value>

    public static func seek(_ stream: MutRef<Value>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try Held.seek(Box.place(stream), from)
    }

    public static func rewind(_ stream: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> {
        try Held.rewind(Box.place(stream))
    }

    public static func streamPosition(_ stream: MutRef<Value>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try Held.streamPosition(Box.place(stream))
    }

    public static func seekRelative(_ stream: MutRef<Value>, _ offset: Swift.Int64) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Held.seekRelative(Box.place(stream), offset)
    }
}

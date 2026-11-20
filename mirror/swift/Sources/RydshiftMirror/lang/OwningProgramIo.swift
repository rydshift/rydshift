// The io traits of a value of the program's that a function generic code holds was made of: each
// the value's own impl, which reads and writes the place the function holds the value in, so
// what it changes stays with the value (`OwningProgram.swift`).

/// The `io::Write` of the program's value a function generic code holds was made of.
public struct ProgramIoWrite<Written: IoWriteWitness, each Argument, Output>: IoWriteWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    static func held(_ writer: MutRef<Value>) -> MutRef<Written.Value> {
        writer.value.programPlace(Written.Value.self)
    }

    public static func write(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Written.write(held(writer), bytes)
    }

    public static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Written.writeVectored(held(writer), buffers)
    }

    public static func isWriteVectored(_ writer: Value) -> Swift.Bool {
        Written.isWriteVectored(writer.programValue(Written.Value.self))
    }

    public static func flush(_ writer: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> {
        try Written.flush(held(writer))
    }

    public static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Written.writeAll(held(writer), bytes)
    }

    public static func writeAllVectored(_ writer: MutRef<Value>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Written.writeAllVectored(held(writer), buffers)
    }

    public static func writeFmt(_ writer: MutRef<Value>, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Written.writeFmt(held(writer), arguments)
    }
}

/// The `io::Read` of the program's value a function generic code holds was made of.
public struct ProgramIoRead<Read: IoReadWitness, each Argument, Output>: IoReadWitness {
    public typealias Value = Owning<repeat each Argument, Output>

    static func held(_ reader: MutRef<Value>) -> MutRef<Read.Value> {
        reader.value.programPlace(Read.Value.self)
    }

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Read.read(held(reader), buf)
    }

    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Read.readBuf(held(reader), buf, cursor)
    }

    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Read.readVectored(held(reader), buffers)
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool {
        Read.isReadVectored(reader.programValue(Read.Value.self))
    }

    public static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Read.readExact(held(reader), buf)
    }

    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Read.readToEnd(held(reader), buf)
    }

    public static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Read.readToString(held(reader), buf)
    }
}

/// The `io::BufRead` of the program's value a function generic code holds was made of.
public struct ProgramIoBufRead<Buffered: IoBufReadWitness, each Argument, Output>: IoBufReadWitness {
    public typealias Value = Owning<repeat each Argument, Output>
    public typealias Bound0 = ProgramIoRead<Buffered.Bound0, repeat each Argument, Output>

    static func held(_ reader: MutRef<Value>) -> MutRef<Buffered.Value> {
        reader.value.programPlace(Buffered.Value.self)
    }

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        try Buffered.fillBuf(held(reader))
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        try Buffered.consume(held(reader), amount)
    }

    public static func readUntil(_ reader: MutRef<Value>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Buffered.readUntil(held(reader), byte, buf)
    }

    public static func skipUntil(_ reader: MutRef<Value>, _ byte: UInt8) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Buffered.skipUntil(held(reader), byte)
    }

    public static func readLine(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Buffered.readLine(held(reader), buf)
    }
}

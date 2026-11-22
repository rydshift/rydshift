// The writers, readers and hashers a trait object of the program's is to a bound by one of its
// supertraits of the standard library's, through the runtime's object of that supertrait
// (`lang/ObjectViews.swift`).

public enum ViewedHasher<View: ObjectView, Inner: HasherWitness>: HasherWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func write(_ hasher: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic) {
        try Inner.write(View.lent(hasher), bytes)
    }

    public static func finish(_ hasher: Value) throws(Panic) -> UInt64 {
        try Inner.finish(View.view(hasher))
    }

    public static func writeU8(_ hasher: MutRef<Value>, _ value: UInt8) throws(Panic) {
        try Inner.writeU8(View.lent(hasher), value)
    }

    public static func writeU16(_ hasher: MutRef<Value>, _ value: UInt16) throws(Panic) {
        try Inner.writeU16(View.lent(hasher), value)
    }

    public static func writeU32(_ hasher: MutRef<Value>, _ value: UInt32) throws(Panic) {
        try Inner.writeU32(View.lent(hasher), value)
    }

    public static func writeU64(_ hasher: MutRef<Value>, _ value: UInt64) throws(Panic) {
        try Inner.writeU64(View.lent(hasher), value)
    }

    public static func writeU128(_ hasher: MutRef<Value>, _ value: UInt128) throws(Panic) {
        try Inner.writeU128(View.lent(hasher), value)
    }

    public static func writeUsize(_ hasher: MutRef<Value>, _ value: Swift.UInt) throws(Panic) {
        try Inner.writeUsize(View.lent(hasher), value)
    }

    public static func writeI8(_ hasher: MutRef<Value>, _ value: Int8) throws(Panic) {
        try Inner.writeI8(View.lent(hasher), value)
    }

    public static func writeI16(_ hasher: MutRef<Value>, _ value: Int16) throws(Panic) {
        try Inner.writeI16(View.lent(hasher), value)
    }

    public static func writeI32(_ hasher: MutRef<Value>, _ value: Int32) throws(Panic) {
        try Inner.writeI32(View.lent(hasher), value)
    }

    public static func writeI64(_ hasher: MutRef<Value>, _ value: Int64) throws(Panic) {
        try Inner.writeI64(View.lent(hasher), value)
    }

    public static func writeI128(_ hasher: MutRef<Value>, _ value: Int128) throws(Panic) {
        try Inner.writeI128(View.lent(hasher), value)
    }

    public static func writeIsize(_ hasher: MutRef<Value>, _ value: Swift.Int) throws(Panic) {
        try Inner.writeIsize(View.lent(hasher), value)
    }

    public static func writeLengthPrefix(_ hasher: MutRef<Value>, _ length: Swift.UInt) throws(Panic) {
        try Inner.writeLengthPrefix(View.lent(hasher), length)
    }

    public static func writeStr(_ hasher: MutRef<Value>, _ text: Str) throws(Panic) {
        try Inner.writeStr(View.lent(hasher), text)
    }
}

public enum ViewedIoWrite<View: ObjectView, Inner: IoWriteWitness>: IoWriteWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func write(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.write(View.lent(writer), bytes)
    }

    public static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.writeVectored(View.lent(writer), buffers)
    }

    public static func isWriteVectored(_ writer: Value) -> Swift.Bool {
        Inner.isWriteVectored(View.view(writer))
    }

    public static func flush(_ writer: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> {
        try Inner.flush(View.lent(writer))
    }

    public static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Inner.writeAll(View.lent(writer), bytes)
    }

    public static func writeAllVectored(_ writer: MutRef<Value>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Inner.writeAllVectored(View.lent(writer), buffers)
    }

    public static func writeFmt(_ writer: MutRef<Value>, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Inner.writeFmt(View.lent(writer), arguments)
    }
}

public enum ViewedIoRead<View: ObjectView, Inner: IoReadWitness>: IoReadWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.read(View.lent(reader), buf)
    }

    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.readBuf(View.lent(reader), buf, cursor)
    }

    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.readVectored(View.lent(reader), buffers)
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool {
        Inner.isReadVectored(View.view(reader))
    }

    public static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Inner.readExact(View.lent(reader), buf)
    }

    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.readToEnd(View.lent(reader), buf)
    }

    public static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.readToString(View.lent(reader), buf)
    }
}

public enum ViewedIoBufRead<View: ObjectView, Inner: IoBufReadWitness>: IoBufReadWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Bound0 = ViewedIoRead<View, Inner.Bound0>

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        try Inner.fillBuf(View.lent(reader))
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        try Inner.consume(View.lent(reader), amount)
    }

    public static func readUntil(_ reader: MutRef<Value>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.readUntil(View.lent(reader), byte, buf)
    }

    public static func skipUntil(_ reader: MutRef<Value>, _ byte: UInt8) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.skipUntil(View.lent(reader), byte)
    }

    public static func readLine(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Inner.readLine(View.lent(reader), buf)
    }
}

public enum ViewedIoSeek<View: ObjectView, Inner: IoSeekWitness>: IoSeekWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func seek(_ stream: MutRef<Value>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try Inner.seek(View.lent(stream), from)
    }

    public static func rewind(_ stream: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> {
        try Inner.rewind(View.lent(stream))
    }

    public static func streamPosition(_ stream: MutRef<Value>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        try Inner.streamPosition(View.lent(stream))
    }

    public static func seekRelative(_ stream: MutRef<Value>, _ offset: Swift.Int64) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Inner.seekRelative(View.lent(stream), offset)
    }
}

public enum ViewedFmtWrite<View: ObjectView, Inner: FmtWriteWitness>: FmtWriteWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func writeStr(_ writer: MutRef<Value>, _ text: Str) throws(Panic) -> FmtResult {
        try Inner.writeStr(View.lent(writer), text)
    }

    public static func writeChar(_ writer: MutRef<Value>, _ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        try Inner.writeChar(View.lent(writer), character)
    }

    public static func writeFmt(_ writer: MutRef<Value>, _ arguments: Arguments) throws(Panic) -> FmtResult {
        try Inner.writeFmt(View.lent(writer), arguments)
    }
}

/// `dyn io::Read`, `dyn io::BufRead` and `dyn io::Seek`: the place each was made from, read through
/// the concrete reader's witnesses so that its own methods and Rust's defaults are kept, and the
/// glue that drops what it owns. A `dyn BufRead` reads as its `Read` supertrait too.

/// The place a trait object reads through: what a `&mut` it was made from reaches, a place of its
/// own for a shared one, or what its box holds.
enum ObjectPlace {
    static func shared<Element>(_ value: Element) -> MutRef<Element> {
        var held = value
        return MutRef(get: { held }, set: { (written: Element) in held = written })
    }

    static func boxed<Element>(_ value: Box<Element>) -> MutRef<Element> {
        MutRef(get: { value.value }, set: { (written: Element) in value.value = written })
    }
}

/// The calls of `Read` an object makes of the reader it was made from.
struct ReadCalls {
    let read: (MutSlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let readBuf: (MutSlice<UInt8>, ReadCursor) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let readExact: (MutSlice<UInt8>) throws(Panic) -> RustResult<(), IoError>
    let readToEnd: (Vec<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let readToString: (RustString) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let readVectored: (MutSlice<MutSlice<UInt8>>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let isReadVectored: () -> Swift.Bool

    init<Reading: IoReadWitness>(_ reader: MutRef<Reading.Value>, _ reading: Reading.Type) {
        read = { (buf: MutSlice<UInt8>) throws(Panic) in try Reading.read(reader, buf) }
        readBuf = { (buf: MutSlice<UInt8>, cursor: ReadCursor) throws(Panic) in try Reading.readBuf(reader, buf, cursor) }
        readVectored = { (buffers: MutSlice<MutSlice<UInt8>>) throws(Panic) in try Reading.readVectored(reader, buffers) }
        isReadVectored = { Reading.isReadVectored(reader.value) }
        readExact = { (buf: MutSlice<UInt8>) throws(Panic) in try Reading.readExact(reader, buf) }
        readToEnd = { (buf: Vec<UInt8>) throws(Panic) in try Reading.readToEnd(reader, buf) }
        readToString = { (buf: RustString) throws(Panic) in try Reading.readToString(reader, buf) }
    }
}

public struct DynIoRead: PlacedObject {
    public var placeAddress: PlaceAddress?
    let calls: ReadCalls
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Reading: IoReadWitness>(
        _ reader: MutRef<Reading.Value>, _ reading: Reading.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        calls = ReadCalls(reader, reading)
        self.glue = glue
        self.layout = layout
    }

    public static func shared<Reading: IoReadWitness>(
        _ value: Reading.Value, _ reading: Reading.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynIoRead {
        DynIoRead(ObjectPlace.shared(value), reading, glue, layout)
    }

    public static func boxed<Reading: IoReadWitness>(
        _ value: Box<Reading.Value>, _ reading: Reading.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynIoRead {
        DynIoRead(ObjectPlace.boxed(value), reading, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `Read`.
    public enum Read: IoReadWitness {
        public typealias Value = DynIoRead

        public static func read(_ reader: MutRef<DynIoRead>, _ buf: MutSlice<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.read(buf)
        }

        public static func readBuf(_ reader: MutRef<DynIoRead>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.readBuf(buf, cursor)
        }

        public static func readVectored(_ reader: MutRef<DynIoRead>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.readVectored(buffers)
        }

        public static func isReadVectored(_ reader: DynIoRead) -> Swift.Bool { reader.calls.isReadVectored() }

        public static func readExact(_ reader: MutRef<DynIoRead>, _ buf: MutSlice<UInt8>) throws(Panic)
            -> RustResult<(), IoError>
        {
            try reader.value.calls.readExact(buf)
        }

        public static func readToEnd(_ reader: MutRef<DynIoRead>, _ buf: Vec<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.readToEnd(buf)
        }

        public static func readToString(_ reader: MutRef<DynIoRead>, _ buf: RustString) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.readToString(buf)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynBufRead: PlacedObject {
    public var placeAddress: PlaceAddress?
    let calls: ReadCalls
    let fillBufCall: () throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError>
    let consumeCall: (Swift.UInt) throws(Panic) -> Void
    let readUntilCall: (UInt8, Vec<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let skipUntilCall: (UInt8) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let readLineCall: (RustString) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Buffering: IoBufReadWitness, Reading: IoReadWitness>(
        _ reader: MutRef<Buffering.Value>, _ buffering: Buffering.Type, _ reading: Reading.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Reading.Value == Buffering.Value {
        calls = ReadCalls(reader, reading)
        fillBufCall = { () throws(Panic) in try Buffering.fillBuf(reader) }
        consumeCall = { (amount: Swift.UInt) throws(Panic) in try Buffering.consume(reader, amount) }
        readUntilCall = { (byte: UInt8, buf: Vec<UInt8>) throws(Panic) in try Buffering.readUntil(reader, byte, buf) }
        skipUntilCall = { (byte: UInt8) throws(Panic) in try Buffering.skipUntil(reader, byte) }
        readLineCall = { (buf: RustString) throws(Panic) in try Buffering.readLine(reader, buf) }
        self.glue = glue
        self.layout = layout
    }

    public static func shared<Buffering: IoBufReadWitness, Reading: IoReadWitness>(
        _ value: Buffering.Value, _ buffering: Buffering.Type, _ reading: Reading.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynBufRead where Reading.Value == Buffering.Value {
        DynBufRead(ObjectPlace.shared(value), buffering, reading, glue, layout)
    }

    public static func boxed<Buffering: IoBufReadWitness, Reading: IoReadWitness>(
        _ value: Box<Buffering.Value>, _ buffering: Buffering.Type, _ reading: Reading.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynBufRead where Reading.Value == Buffering.Value {
        DynBufRead(ObjectPlace.boxed(value), buffering, reading, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's `Read`, its supertrait's.
    public enum Read: IoReadWitness {
        public typealias Value = DynBufRead

        public static func read(_ reader: MutRef<DynBufRead>, _ buf: MutSlice<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.read(buf)
        }

        public static func readBuf(_ reader: MutRef<DynBufRead>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.readBuf(buf, cursor)
        }

        public static func readVectored(_ reader: MutRef<DynBufRead>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.readVectored(buffers)
        }

        public static func isReadVectored(_ reader: DynBufRead) -> Swift.Bool { reader.calls.isReadVectored() }

        public static func readExact(_ reader: MutRef<DynBufRead>, _ buf: MutSlice<UInt8>) throws(Panic)
            -> RustResult<(), IoError>
        {
            try reader.value.calls.readExact(buf)
        }

        public static func readToEnd(_ reader: MutRef<DynBufRead>, _ buf: Vec<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.readToEnd(buf)
        }

        public static func readToString(_ reader: MutRef<DynBufRead>, _ buf: RustString) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.calls.readToString(buf)
        }
    }

    /// The object's own `BufRead`.
    public enum BufRead: IoBufReadWitness {
        public typealias Value = DynBufRead
        public typealias Bound0 = DynBufRead.Read

        public static func fillBuf(_ reader: MutRef<DynBufRead>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
            try reader.value.fillBufCall()
        }

        public static func consume(_ reader: MutRef<DynBufRead>, _ amount: Swift.UInt) throws(Panic) {
            try reader.value.consumeCall(amount)
        }

        public static func readUntil(_ reader: MutRef<DynBufRead>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.readUntilCall(byte, buf)
        }

        public static func skipUntil(_ reader: MutRef<DynBufRead>, _ byte: UInt8) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.skipUntilCall(byte)
        }

        public static func readLine(_ reader: MutRef<DynBufRead>, _ buf: RustString) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try reader.value.readLineCall(buf)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynSeek: PlacedObject {
    public var placeAddress: PlaceAddress?
    let seekCall: (SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError>
    let rewindCall: () throws(Panic) -> RustResult<(), IoError>
    let streamPositionCall: () throws(Panic) -> RustResult<Swift.UInt64, IoError>
    let seekRelativeCall: (Swift.Int64) throws(Panic) -> RustResult<(), IoError>
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Seeking: IoSeekWitness>(
        _ stream: MutRef<Seeking.Value>, _ seeking: Seeking.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        seekCall = { (from: SeekFrom) throws(Panic) in try Seeking.seek(stream, from) }
        rewindCall = { () throws(Panic) in try Seeking.rewind(stream) }
        streamPositionCall = { () throws(Panic) in try Seeking.streamPosition(stream) }
        seekRelativeCall = { (offset: Swift.Int64) throws(Panic) in try Seeking.seekRelative(stream, offset) }
        self.glue = glue
        self.layout = layout
    }

    public static func shared<Seeking: IoSeekWitness>(
        _ value: Seeking.Value, _ seeking: Seeking.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynSeek {
        DynSeek(ObjectPlace.shared(value), seeking, glue, layout)
    }

    public static func boxed<Seeking: IoSeekWitness>(
        _ value: Box<Seeking.Value>, _ seeking: Seeking.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynSeek {
        DynSeek(ObjectPlace.boxed(value), seeking, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `Seek`.
    public enum Seek: IoSeekWitness {
        public typealias Value = DynSeek

        public static func seek(_ stream: MutRef<DynSeek>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
            try stream.value.seekCall(from)
        }

        public static func rewind(_ stream: MutRef<DynSeek>) throws(Panic) -> RustResult<(), IoError> {
            try stream.value.rewindCall()
        }

        public static func streamPosition(_ stream: MutRef<DynSeek>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
            try stream.value.streamPositionCall()
        }

        public static func seekRelative(_ stream: MutRef<DynSeek>, _ offset: Swift.Int64) throws(Panic)
            -> RustResult<(), IoError>
        {
            try stream.value.seekRelativeCall(offset)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

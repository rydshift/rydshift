/// `dyn io::Write`: the place it was made from, written through the concrete writer's witness so
/// that its own methods and Rust's defaults are kept, and the glue that drops what it owns.
public struct DynIoWrite: PlacedObject {
    public var placeAddress: PlaceAddress?
    let writeCall: (ArraySlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let flushCall: () throws(Panic) -> RustResult<(), IoError>
    let writeAllCall: (ArraySlice<UInt8>) throws(Panic) -> RustResult<(), IoError>
    let writeFmtCall: (Arguments) throws(Panic) -> RustResult<(), IoError>
    let writeVectoredCall: (ArraySlice<ArraySlice<UInt8>>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let isWriteVectoredCall: () -> Swift.Bool
    let writeAllVectoredCall: (MutSlice<ArraySlice<UInt8>>) throws(Panic) -> RustResult<(), IoError>
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Writing: IoWriteWitness>(
        _ writer: MutRef<Writing.Value>,
        _ writing: Writing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        writeCall = { (bytes: ArraySlice<UInt8>) throws(Panic) in try Writing.write(writer, bytes) }
        flushCall = { () throws(Panic) in try Writing.flush(writer) }
        writeAllCall = { (bytes: ArraySlice<UInt8>) throws(Panic) in try Writing.writeAll(writer, bytes) }
        writeFmtCall = { (arguments: Arguments) throws(Panic) in try Writing.writeFmt(writer, arguments) }
        writeVectoredCall = { (buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic) in
            try Writing.writeVectored(writer, buffers)
        }
        isWriteVectoredCall = { Writing.isWriteVectored(writer.value) }
        writeAllVectoredCall = { (buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic) in
            try Writing.writeAllVectored(writer, buffers)
        }
        self.glue = glue
        self.layout = layout
    }

    /// A shared `dyn io::Write`, which nothing writes through, over a place of its own.
    public static func shared<Writing: IoWriteWitness>(
        _ value: Writing.Value,
        _ writing: Writing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynIoWrite {
        var held = value
        let place = MutRef<Writing.Value>(
            get: { held },
            set: { (written: Writing.Value) in held = written }
        )
        return DynIoWrite(place, writing, glue, layout)
    }

    /// A boxed object changes the value held by its box and owns its glue.
    public static func boxed<Writing: IoWriteWitness>(
        _ value: Box<Writing.Value>,
        _ writing: Writing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynIoWrite {
        let place = MutRef<Writing.Value>(
            get: { value.value },
            set: { (written: Writing.Value) in value.value = written }
        )
        return DynIoWrite(place, writing, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `io::Write`, by a `&mut` of it or by the object a `&mut` of it is.
    public enum Write: IoWriteWitness {
        public typealias Value = DynIoWrite

        public static func write(_ writer: MutRef<DynIoWrite>, _ bytes: ArraySlice<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try writer.value.writeCall(bytes)
        }

        public static func write(_ writer: DynIoWrite, _ bytes: ArraySlice<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            try writer.writeCall(bytes)
        }

        public static func flush(_ writer: MutRef<DynIoWrite>) throws(Panic) -> RustResult<(), IoError> {
            try writer.value.flushCall()
        }

        public static func writeVectored(_ writer: MutRef<DynIoWrite>, _ buffers: ArraySlice<ArraySlice<UInt8>>)
            throws(Panic) -> RustResult<Swift.UInt, IoError>
        {
            try writer.value.writeVectoredCall(buffers)
        }

        public static func isWriteVectored(_ writer: DynIoWrite) -> Swift.Bool { writer.isWriteVectoredCall() }

        public static func writeAllVectored(_ writer: MutRef<DynIoWrite>, _ buffers: MutSlice<ArraySlice<UInt8>>)
            throws(Panic) -> RustResult<(), IoError>
        {
            try writer.value.writeAllVectoredCall(buffers)
        }

        public static func flush(_ writer: DynIoWrite) throws(Panic) -> RustResult<(), IoError> {
            try writer.flushCall()
        }

        public static func writeAll(_ writer: MutRef<DynIoWrite>, _ bytes: ArraySlice<UInt8>) throws(Panic)
            -> RustResult<(), IoError>
        {
            try writer.value.writeAllCall(bytes)
        }

        public static func writeAll(_ writer: DynIoWrite, _ bytes: ArraySlice<UInt8>) throws(Panic)
            -> RustResult<(), IoError>
        {
            try writer.writeAllCall(bytes)
        }

        public static func writeFmt(_ writer: MutRef<DynIoWrite>, _ arguments: Arguments) throws(Panic)
            -> RustResult<(), IoError>
        {
            try writer.value.writeFmtCall(arguments)
        }

        public static func writeFmt(_ writer: DynIoWrite, _ arguments: Arguments) throws(Panic)
            -> RustResult<(), IoError>
        {
            try writer.writeFmtCall(arguments)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

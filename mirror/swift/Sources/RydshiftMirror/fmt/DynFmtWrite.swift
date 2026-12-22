/// `dyn fmt::Write`: the place it was made from, written through the concrete writer's witness so
/// that its own methods and Rust's defaults are kept, and the glue that drops what it owns.
public struct DynFmtWrite: PlacedObject {
    public var placeAddress: PlaceAddress?
    let writeStrCall: (Str) throws(Panic) -> FmtResult
    let writeCharCall: (Unicode.Scalar) throws(Panic) -> FmtResult
    let writeFmtCall: (Arguments) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Writing: FmtWriteWitness>(
        _ writer: MutRef<Writing.Value>,
        _ writing: Writing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        writeStrCall = { (text: Str) throws(Panic) in try Writing.writeStr(writer, text) }
        writeCharCall = { (character: Unicode.Scalar) throws(Panic) in
            try Writing.writeChar(writer, character)
        }
        writeFmtCall = { (arguments: Arguments) throws(Panic) in try Writing.writeFmt(writer, arguments) }
        self.glue = glue
        self.layout = layout
    }

    /// A shared `dyn fmt::Write`, which nothing writes through, over a place of its own.
    public static func shared<Writing: FmtWriteWitness>(
        _ value: Writing.Value,
        _ writing: Writing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynFmtWrite {
        var held = value
        let place = MutRef<Writing.Value>(
            get: { held },
            set: { (written: Writing.Value) in held = written }
        )
        return DynFmtWrite(place, writing, glue, layout)
    }

    /// A boxed object changes the value held by its box and owns its glue.
    public static func boxed<Writing: FmtWriteWitness>(
        _ value: Box<Writing.Value>,
        _ writing: Writing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynFmtWrite {
        let place = MutRef<Writing.Value>(
            get: { value.value },
            set: { (written: Writing.Value) in value.value = written }
        )
        return DynFmtWrite(place, writing, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// `write_str`, `write_char` and `write_fmt` of the object, as `write!` calls them on a
    /// writer: the concrete writer's, through the place it was made from.
    public func writeStr(_ text: Str) throws(Panic) -> FmtResult {
        try writeStrCall(text)
    }

    public func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        try writeCharCall(character)
    }

    public func writeFmt(_ arguments: Arguments) throws(Panic) -> FmtResult {
        try writeFmtCall(arguments)
    }

    /// The object's own `fmt::Write`, by a `&mut` of it.
    public enum Write: FmtWriteWitness {
        public typealias Value = DynFmtWrite

        public static func writeStr(_ writer: MutRef<DynFmtWrite>, _ text: Str) throws(Panic) -> FmtResult {
            try writer.value.writeStrCall(text)
        }

        public static func writeChar(
            _ writer: MutRef<DynFmtWrite>, _ character: Unicode.Scalar
        ) throws(Panic) -> FmtResult {
            try writer.value.writeCharCall(character)
        }

        public static func writeFmt(
            _ writer: MutRef<DynFmtWrite>, _ arguments: Arguments
        ) throws(Panic) -> FmtResult {
            try writer.value.writeFmtCall(arguments)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

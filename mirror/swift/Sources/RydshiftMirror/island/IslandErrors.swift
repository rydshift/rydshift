/// What crosses to an island of the errors of I/O and text, and of an error trait object it gives
/// back a reference to (`rydshift_island/src/wire/io.rs`). An `io::Error` is a byte that says
/// which it is, then what it holds: 0, the operating system's code; 1, its kind; 2, its kind and
/// the library's message; 4, its kind and the handle of a payload of the program's, which the
/// island holds (`IslandHostErrors`); 5, its kind and the address of a payload the island keeps,
/// which the program holds by that address, and which the island follows with the payload's
/// size and alignment as it gives one back. A reference to one the island gives back keeps its
/// payload where it is: 6, its kind and the address of a reference to the island's payload, which
/// the island keeps until nothing holds it, with the payload's size and alignment; 7, its kind and
/// the handle of a payload of the program's, read where it is. A payload of a type of the island's
/// crate that the program made an error object of crosses as its value, 8: to the island, its
/// kind, its handle, as 4's, the identity of its type and its value's bytes after their length,
/// which an island that holds the type reads in place of the handle; from the island, which gives
/// one only where the program holds its type, its kind, the identity and the value
/// (`IslandPayloads`). A kind is its name.

/// An error an island keeps, which the program holds by its address: one it owns drops as the
/// program drops it, and the slot of a reference the island gave back is let go of once nothing
/// of the program holds it.
final class IslandErrorKept {
    let entries: IslandEntries
    let address: Swift.UInt
    let owned: Swift.Bool

    init(_ entries: IslandEntries, _ address: Swift.UInt, owned: Swift.Bool) {
        self.entries = entries
        self.address = address
        self.owned = owned
    }

    deinit {
        guard !owned else { return }
        do throws(Panic) {
            try release()
        } catch {
            fatalError("rydshift: the island panicked letting go of a reference to an error, which runs no destructor")
        }
    }

    /// Formats the error as the island formats it, by `formatter`'s options, where it writes.
    func format(debug: Swift.Bool, _ formatter: Formatter) throws(Panic) -> FmtResult {
        var writer = Island.begin()
        writer.number(address)
        writer.bool(debug)
        try Island.formatter.encode(formatter, &writer)
        var reader = try Island.send(entries, writer) { entries.errorFormat() }
        guard try !reader.tag(of: "a formatting's result") else {
            try reader.finish()
            return .err(FmtError())
        }
        let text = try IslandCodecs.text.decode(&reader)
        try reader.finish()
        try Island.formatted(formatter, text)
        return .ok(())
    }

    /// The error's source, which the island keeps for as long as the program holds it.
    func source() throws(Panic) -> DynError? {
        var writer = Island.begin()
        writer.number(address)
        var reader = try Island.send(entries, writer) { entries.errorSource() }
        guard try reader.tag(of: "an error's source") else {
            try reader.finish()
            return nil
        }
        let source = try IslandCodecs.kept(entries, &reader, owned: false)
        try reader.finish()
        return source
    }

    /// The error's deprecated description, as the island gives it.
    func description() throws(Panic) -> Str {
        var writer = Island.begin()
        writer.number(address)
        var reader = try Island.send(entries, writer) { entries.errorDescription() }
        let description = try IslandCodecs.text.decode(&reader)
        try reader.finish()
        return description
    }

    /// The error's deprecated cause, which the island keeps for as long as the program holds it.
    func cause() throws(Panic) -> DynError? {
        var writer = Island.begin()
        writer.number(address)
        var reader = try Island.send(entries, writer) { entries.errorCause() }
        guard try reader.tag(of: "an error's cause") else {
            try reader.finish()
            return nil
        }
        let cause = try IslandCodecs.kept(entries, &reader, owned: false)
        try reader.finish()
        return cause
    }

    /// Lets go of the error the island keeps.
    func release() throws(Panic) {
        try Island.call(entries) { entries.errorRelease(address) }
    }
}

extension IslandCodecs {
    /// An error `entries`' island keeps, as it says where: its address, then its size and
    /// alignment, which `size_of_val` and `align_of_val` read.
    static func kept(
        _ entries: IslandEntries, _ reader: inout IslandReader, owned: Swift.Bool
    ) throws(Panic) -> DynError {
        let address = try reader.number(Swift.UInt.self)
        let size = try reader.number(Swift.UInt.self)
        let align = try reader.number(Swift.UInt.self)
        guard let size = Swift.Int(exactly: size), let align = Swift.Int(exactly: align) else {
            fatalError("rydshift: the island gave an error a layout larger than memory")
        }
        return DynError(
            kept: IslandErrorKept(entries, address, owned: owned), owned: owned,
            layout: RustLayout(size: size, align: align))
    }

    static var kinds: IslandCodec<Swift.String> {
        IslandCodec(
            encode: { (value: Swift.String, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.text.encode(Str(bytes: Array(value.utf8)[...]), &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Swift.String in
                let name = Swift.String(decoding: try IslandCodecs.text.decode(&reader).bytes, as: UTF8.self)
                guard IoError.discriminants[name] != nil else {
                    fatalError("rydshift: the island named no kind of an I/O error: \(name)")
                }
                return name
            })
    }

    /// `io::Error`, which crosses to the island `entries` reach: a payload of the program's stays
    /// the program's, held by the island through its handle.
    public static func ioError(_ entries: IslandEntries) -> IslandCodec<IoError> {
        IslandCodec(
            encode: { (value: IoError, writer: inout IslandWriter) throws(Panic) in
                switch value.repr {
                case .os(let code):
                    writer.number(UInt8(0))
                    writer.number(code)
                case .kind(let kind):
                    writer.number(UInt8(1))
                    try kinds.encode(kind, &writer)
                case .simpleMessage(let kind, let message):
                    writer.number(UInt8(2))
                    try kinds.encode(kind, &writer)
                    try IslandCodecs.text.encode(Str(bytes: Array(message.utf8)[...]), &writer)
                case .custom(let kind, let error):
                    writer.parts += 1
                    // A payload this crate's support keeps goes back to it. One another crate's
                    // keeps, in a slot of that crate's type, is the program's to this one, as any.
                    if let kept = error.value.kept, kept.entries.key.description == entries.key.description {
                        writer.number(UInt8(5))
                        try kinds.encode(kind, &writer)
                        writer.number(kept.address)
                        return
                    }
                    guard let payload = error.value.payload else {
                        writer.number(UInt8(4))
                        try kinds.encode(kind, &writer)
                        writer.number(IslandHostErrors.shared.lend(error.value))
                        return
                    }
                    writer.number(UInt8(8))
                    try kinds.encode(kind, &writer)
                    writer.number(IslandHostErrors.shared.lend(error.value))
                    try IslandCodecs.text.encode(Str(bytes: Array(payload.identity.utf8)[...]), &writer)
                    var value = writer.part()
                    try payload.encode(&value)
                    writer.took(value)
                    try writer.length(value.bytes.count)
                    writer.raw(value.bytes[...])
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> IoError in
                let form = try reader.number(UInt8.self)
                if form > 2 { reader.parts += 1 }
                switch form {
                case 0: return IoError(code: try reader.number(Int32.self))
                case 1: return IoError.fromKind(try kinds.decode(&reader))
                case 2:
                    let kind = try kinds.decode(&reader)
                    let message = try IslandCodecs.text.decode(&reader)
                    return IoError(kind: kind, message: Swift.String(decoding: message.bytes, as: UTF8.self))
                case 4:
                    let kind = try kinds.decode(&reader)
                    let handle = try reader.number(UInt64.self)
                    return IoError.new(kind, Box(IslandHostErrors.shared.takeBack(handle)))
                case 5:
                    let kind = try kinds.decode(&reader)
                    return IoError.new(kind, Box(try IslandCodecs.kept(entries, &reader, owned: true)))
                case 6:
                    let kind = try kinds.decode(&reader)
                    return IoError.new(kind, Box(try IslandCodecs.kept(entries, &reader, owned: false)))
                case 7:
                    let kind = try kinds.decode(&reader)
                    let handle = try reader.number(UInt64.self)
                    return IoError.new(kind, Box(IslandHostErrors.shared.held(handle)))
                case 8:
                    let kind = try kinds.decode(&reader)
                    let identity = Swift.String(decoding: try IslandCodecs.text.decode(&reader).bytes, as: UTF8.self)
                    return IoError.new(kind, try IslandPayloads.shared.reader(identity)(&reader))
                case let tag:
                    fatalError("rydshift: the island gave an `io::Error` of no form it has (\(tag))")
                }
            })
    }

    /// A reference to an error trait object the island `entries` reach gives back.
    public static func errorObject(_ entries: IslandEntries) -> IslandCodec<DynError> {
        IslandCodec(
            encode: { (value: DynError, writer: inout IslandWriter) throws(Panic) in
                // An error this crate's support keeps goes back to it where it is. The
                // program's is lent by a handle.
                if let kept = value.kept, kept.entries.key.description == entries.key.description {
                    writer.number(UInt8(0))
                    writer.number(kept.address)
                    return
                }
                writer.number(UInt8(1))
                writer.number(IslandHostErrors.shared.lend(value))
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> DynError in
                try IslandCodecs.kept(entries, &reader, owned: false)
            })
    }

    /// Text that is not UTF-8, which crosses as its bytes, the vector it holds them in.
    public static var fromUtf8Error: IslandCodec<FromUtf8Error> {
        IslandCodec(
            encode: { (value: FromUtf8Error, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.vec(IslandCodecs.u8).encode(value.bytes, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> FromUtf8Error in
                let bytes = try IslandCodecs.vec(IslandCodecs.u8).decode(&reader)
                guard case .err(let error) = RustString.fromUtf8(bytes) else {
                    fatalError("rydshift: the island gave UTF-8 as the bytes of an error of text that is not")
                }
                return error
            })
    }
}

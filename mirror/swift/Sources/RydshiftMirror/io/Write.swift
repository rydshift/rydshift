/// The witness of an impl of `io::Write`. Its `write_all` and `write_fmt` are Rust's defaults,
/// made of its `write` and its `write_all`.
public protocol IoWriteWitness {
    associatedtype Value
    static func write(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    /// `write_vectored`, of the buffers each an `IoSlice` views.
    static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    static func isWriteVectored(_ writer: Value) -> Swift.Bool
    static func flush(_ writer: MutRef<Value>) throws(Panic) -> RustResult<(), IoError>
    static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    /// `write_all_vectored`, which may move the caller's buffers past what it wrote.
    static func writeAllVectored(_ writer: MutRef<Value>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    static func writeFmt(_ writer: MutRef<Value>, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
}

extension IoWriteWitness {
    /// `write` until every byte is taken, an `Interrupted` error tried again, and a write that
    /// takes nothing failing with `WriteZero`. Nothing is written of no bytes.
    public static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        var rest = bytes
        while !rest.isEmpty {
            switch try write(writer, rest) {
            case .ok(let count):
                if count == 0 { return .err(IoError.writeAllEof) }
                guard count <= Swift.UInt(rest.count) else {
                    try Panics.raise(
                        "range start index \(count) out of range for slice of length \(rest.count)",
                        at: StdLocations.current.text.ioWriteAllSlice)
                }
                rest = rest.dropFirst(Int(count))
            case .err(let error):
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
        }
        return .ok(())
    }

    /// Each piece the formatter writes by `write_all`, the writer's first error given back, and a
    /// panic where an implementation failed on its own while the writer did not.
    public static func writeFmt(_ writer: MutRef<Value>, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try writeFmt(writer, arguments, failingAt: StdLocations.current.text.ioWriteFmtFormatterError)
    }

    /// `write_fmt`'s default, its panic at `location`: the program's instance of it, or the
    /// standard library's own, which a standard stream's is.
    static func writeFmt(_ writer: MutRef<Value>, _ arguments: Arguments, failingAt location: Location) throws(Panic)
        -> RustResult<(), IoError>
    {
        if let text = arguments.asStr() { return try writeAll(writer, text.bytes) }
        let sink = IoWriteSink(writer, Self.self)
        if case .ok = try arguments.write(to: sink) { return .ok(()) }
        if let failure = sink.failure { return .err(failure) }
        try Panics.raise(bytes: Array(streamDidNot.utf8), .literal, at: location)
    }
}

/// Rust's adapter of an `io::Write` to `fmt::Write`: each piece by `write_all`, keeping the
/// writer's error.
final class IoWriteSink<Writing: IoWriteWitness>: FormatSink {
    let writer: MutRef<Writing.Value>
    var failure: IoError?

    init(_ writer: MutRef<Writing.Value>, _ writing: Writing.Type) {
        self.writer = writer
    }

    func writeStr(_ text: Str) throws(Panic) -> FmtResult {
        switch try Writing.writeAll(writer, text.bytes) {
        case .ok: return .ok(())
        case .err(let error):
            failure = error
            return .err(FmtError())
        }
    }

    func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        try writeStr(Str(bytes: Char.utf8(character)[...]))
    }
}

extension IoError {
    /// `Error::WRITE_ALL_EOF`, what `write_all` gives where a write takes nothing.
    static let writeAllEof = IoError(kind: "WriteZero", message: "failed to write whole buffer")
}

/// `impl io::Write for Vec<u8>`: every byte pushed, which never fails.
public enum VecWrite: IoWriteWitness {
    public typealias Value = Vec<UInt8>

    public static func write(_ writer: MutRef<Vec<UInt8>>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        _ = try writeAll(writer, bytes)
        return .ok(Swift.UInt(bytes.count))
    }

    public static func flush(_ writer: MutRef<Vec<UInt8>>) -> RustResult<(), IoError> {
        .ok(())
    }

    public static func writeAll(_ writer: MutRef<Vec<UInt8>>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let vector = writer.value
        try vector.reserve(Swift.UInt(bytes.count))
        vector.elements.append(contentsOf: bytes)
        return .ok(())
    }

    /// Room for every buffer reserved at once, then each pushed.
    public static func writeVectored(_ writer: MutRef<Vec<UInt8>>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let total = IoSlices.total(buffers)
        let vector = writer.value
        try vector.reserve(Swift.UInt(total))
        for buffer in buffers { _ = try writeAll(writer, buffer) }
        return .ok(Swift.UInt(total))
    }

    public static func isWriteVectored(_ writer: Vec<UInt8>) -> Swift.Bool { true }

    public static func writeAllVectored(_ writer: MutRef<Vec<UInt8>>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        _ = try writeVectored(writer, buffers.shared)
        return .ok(())
    }
}

/// `impl io::Write for VecDeque<u8>`: every byte pushed at the back, which never fails.
public enum VecDequeWrite: IoWriteWitness {
    public typealias Value = VecDeque<UInt8>

    public static func write(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        _ = try writeAll(writer, bytes)
        return .ok(Swift.UInt(bytes.count))
    }

    public static func flush(_ writer: MutRef<Value>) -> RustResult<(), IoError> { .ok(()) }

    public static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        // `Extend<&u8>` of a slice's iterator: room for every byte at once, then each pushed.
        try writer.value.reserve(Swift.UInt(bytes.count))
        for byte in bytes { try writer.value.pushBack(byte) }
        return .ok(())
    }

    /// Room for every buffer reserved at once, then each extended.
    public static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let total = IoSlices.total(buffers)
        try writer.value.reserve(Swift.UInt(total))
        for buffer in buffers { _ = try writeAll(writer, buffer) }
        return .ok(Swift.UInt(total))
    }

    public static func isWriteVectored(_ writer: Value) -> Swift.Bool { true }

    public static func writeAllVectored(_ writer: MutRef<Value>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        _ = try writeVectored(writer, buffers.shared)
        return .ok(())
    }
}

/// `impl io::Write for &mut [u8]`: as many bytes as the slice has room for, written at its front,
/// and the slice left to what they did not fill. `write_all` fails once it is full.
public enum SliceWrite: IoWriteWitness {
    public typealias Value = MutSlice<UInt8>

    public static func write(_ writer: MutRef<MutSlice<UInt8>>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let slice = writer.value
        let amount = Swift.min(slice.count, bytes.count)
        let bounds = slice.start..<(slice.start + amount)
        let written = bytes.prefix(amount)
        slice.update { (held: inout [UInt8]) in held.replaceSubrange(bounds, with: written) }
        writer.value = slice.window(amount..<slice.count)
        return .ok(Swift.UInt(amount))
    }

    public static func flush(_ writer: MutRef<MutSlice<UInt8>>) throws(Panic) -> RustResult<(), IoError> {
        .ok(())
    }

    public static func writeAll(_ writer: MutRef<MutSlice<UInt8>>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        guard case .ok(let amount) = try write(writer, bytes), amount == Swift.UInt(bytes.count) else {
            return .err(IoError.writeAllEof)
        }
        return .ok(())
    }

    /// Each buffer written in turn until the slice is full.
    public static func writeVectored(_ writer: MutRef<MutSlice<UInt8>>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        var written: Swift.UInt = 0
        for buffer in buffers {
            if case .ok(let count) = try write(writer, buffer) { written += count }
            if writer.value.count == 0 { break }
        }
        return .ok(written)
    }

    public static func isWriteVectored(_ writer: MutSlice<UInt8>) -> Swift.Bool { true }

    public static func writeAllVectored(_ writer: MutRef<MutSlice<UInt8>>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try IoSlices.eachWrittenWhole(buffers) { (buffer: ArraySlice<UInt8>) throws(Panic) in try write(writer, buffer) }
    }
}

/// `io::Write` of standard output's handle or its lock, `Writer`: its line writer's, under its lock.
public enum StdoutWrite<Writer>: IoWriteWitness {
    public typealias Value = Writer

    public static func write(_ writer: MutRef<Writer>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Io.stdoutWrite(writer.value, bytes)
    }

    public static func flush(_ writer: MutRef<Writer>) throws(Panic) -> RustResult<(), IoError> {
        try Io.stdoutFlush(writer.value)
    }

    public static func writeAll(_ writer: MutRef<Writer>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Io.stdoutWriteAll(writer.value, bytes)
    }

    public static func writeFmt(_ writer: MutRef<Writer>, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Io.stdoutWriteFmt(writer.value, arguments)
    }

    public static func writeVectored(_ writer: MutRef<Writer>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try Io.stdoutWriteVectored(writer.value, buffers)
    }

    public static func isWriteVectored(_ writer: Writer) -> Swift.Bool { true }
}

/// `io::Write` of standard error's handle or its lock, `Writer`: the raw stream's, under its lock.
public enum StderrWrite<Writer>: IoWriteWitness {
    public typealias Value = Writer

    public static func write(_ writer: MutRef<Writer>, _ bytes: ArraySlice<UInt8>)
        -> RustResult<Swift.UInt, IoError>
    {
        Io.stderrWrite(writer.value, bytes)
    }

    public static func flush(_ writer: MutRef<Writer>) -> RustResult<(), IoError> {
        Io.stderrFlush(writer.value)
    }

    public static func writeAll(_ writer: MutRef<Writer>, _ bytes: ArraySlice<UInt8>)
        -> RustResult<(), IoError>
    {
        Io.stderrWriteAll(writer.value, bytes)
    }

    public static func writeFmt(_ writer: MutRef<Writer>, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Io.stderrWriteFmt(writer.value, arguments)
    }

    public static func writeVectored(_ writer: MutRef<Writer>, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        -> RustResult<Swift.UInt, IoError>
    {
        Io.stderrWriteVectored(writer.value, buffers)
    }

    public static func isWriteVectored(_ writer: Writer) -> Swift.Bool { true }
}

/// Rust's `impl io::Write for &mut W`: `W`'s, of the writer the borrow holds.
public enum MutRefIoWrite<Held: IoWriteWitness>: IoWriteWitness {
    public typealias Value = MutRef<Held.Value>

    public static func write(_ writer: MutRef<MutRef<Held.Value>>, _ bytes: ArraySlice<UInt8>)
        throws(Panic) -> RustResult<Swift.UInt, IoError>
    {
        try Held.write(writer.value, bytes)
    }

    public static func flush(_ writer: MutRef<MutRef<Held.Value>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Held.flush(writer.value)
    }

    public static func writeAll(_ writer: MutRef<MutRef<Held.Value>>, _ bytes: ArraySlice<UInt8>)
        throws(Panic) -> RustResult<(), IoError>
    {
        try Held.writeAll(writer.value, bytes)
    }

    public static func writeFmt(_ writer: MutRef<MutRef<Held.Value>>, _ arguments: Arguments)
        throws(Panic) -> RustResult<(), IoError>
    {
        try Held.writeFmt(writer.value, arguments)
    }

    public static func writeVectored(_ writer: MutRef<MutRef<Held.Value>>, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        throws(Panic) -> RustResult<Swift.UInt, IoError>
    {
        try Held.writeVectored(writer.value, buffers)
    }

    public static func isWriteVectored(_ writer: MutRef<Held.Value>) -> Swift.Bool {
        Held.isWriteVectored(writer.value)
    }

    public static func writeAllVectored(_ writer: MutRef<MutRef<Held.Value>>, _ buffers: MutSlice<ArraySlice<UInt8>>)
        throws(Panic) -> RustResult<(), IoError>
    {
        try Held.writeAllVectored(writer.value, buffers)
    }
}

/// Rust's `impl io::Write for Box<W>`: `W`'s, of the writer the box holds.
public enum BoxIoWrite<Held: IoWriteWitness>: IoWriteWitness {
    public typealias Value = Box<Held.Value>

    static func held(_ writer: MutRef<Box<Held.Value>>) -> MutRef<Held.Value> {
        let boxed = writer.value
        return MutRef(get: { boxed.value }, set: { (written: Held.Value) in boxed.value = written })
    }

    public static func write(_ writer: MutRef<Box<Held.Value>>, _ bytes: ArraySlice<UInt8>)
        throws(Panic) -> RustResult<Swift.UInt, IoError>
    {
        try Held.write(held(writer), bytes)
    }

    public static func flush(_ writer: MutRef<Box<Held.Value>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try Held.flush(held(writer))
    }

    public static func writeAll(_ writer: MutRef<Box<Held.Value>>, _ bytes: ArraySlice<UInt8>)
        throws(Panic) -> RustResult<(), IoError>
    {
        try Held.writeAll(held(writer), bytes)
    }

    public static func writeFmt(_ writer: MutRef<Box<Held.Value>>, _ arguments: Arguments)
        throws(Panic) -> RustResult<(), IoError>
    {
        try Held.writeFmt(held(writer), arguments)
    }

    public static func writeVectored(_ writer: MutRef<Box<Held.Value>>, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        throws(Panic) -> RustResult<Swift.UInt, IoError>
    {
        try Held.writeVectored(held(writer), buffers)
    }

    public static func isWriteVectored(_ writer: Box<Held.Value>) -> Swift.Bool { Held.isWriteVectored(writer.value) }

    public static func writeAllVectored(_ writer: MutRef<Box<Held.Value>>, _ buffers: MutSlice<ArraySlice<UInt8>>)
        throws(Panic) -> RustResult<(), IoError>
    {
        try Held.writeAllVectored(held(writer), buffers)
    }
}

extension MutRef {
    /// A `&mut` of an object of the runtime's that is changed in place: the object, which no
    /// write replaces.
    public static func of(_ object: Element) -> MutRef<Element> {
        MutRef(get: { object }, set: { _ in })
    }
}

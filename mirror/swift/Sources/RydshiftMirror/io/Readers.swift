/// The standard library's readers: a byte slice and a cursor, with their witnesses of `Read`,
/// `BufRead` and `Seek`, and a cursor's of `Write`.

/// `impl Read for &[u8]` and `impl BufRead for &[u8]`: the reader is the place of the slice,
/// which each read moves past what it gave.
public enum SliceRead: IoReadWitness, IoBufReadWitness {
    public typealias Bound0 = SliceRead
    public typealias Value = ArraySlice<UInt8>

    /// Read into the cursor as it is, which stays as initialized as it was.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try read(reader, buf)
    }

    public static func read(_ reader: MutRef<ArraySlice<UInt8>>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = reader.value
        let amount = Swift.min(buf.count, held.count)
        for (offset, byte) in held.prefix(amount).enumerated() { buf[offset] = byte }
        reader.value = held.dropFirst(amount)
        return .ok(Swift.UInt(amount))
    }

    /// Each buffer read into in turn until the slice is read out.
    public static func readVectored(_ reader: MutRef<ArraySlice<UInt8>>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        var read: Swift.UInt = 0
        for index in 0..<buffers.count {
            if case .ok(let count) = try self.read(reader, buffers[index]) { read += count }
            if reader.value.isEmpty { break }
        }
        return .ok(read)
    }

    public static func isReadVectored(_ reader: ArraySlice<UInt8>) -> Swift.Bool { true }

    public static func readExact(_ reader: MutRef<ArraySlice<UInt8>>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let held = reader.value
        if buf.count > held.count {
            reader.value = held.suffix(0)
            return .err(IoError.readExactEof)
        }
        for (offset, byte) in held.prefix(buf.count).enumerated() { buf[offset] = byte }
        reader.value = held.dropFirst(buf.count)
        return .ok(())
    }

    public static func readToEnd(_ reader: MutRef<ArraySlice<UInt8>>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = reader.value
        try buf.reserve(Swift.UInt(held.count))
        buf.elements.append(contentsOf: held)
        reader.value = held.suffix(0)
        return .ok(Swift.UInt(held.count))
    }

    public static func readToString(_ reader: MutRef<ArraySlice<UInt8>>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        if Str.utf8Error(reader.value) != nil { return .err(IoError.invalidUtf8) }
        return try IoReads.appendToString(buf) { (bytes: Vec<UInt8>) throws(Panic) in
            try readToEnd(reader, bytes)
        }
    }

    public static func fillBuf(_ reader: MutRef<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<ArraySlice<UInt8>, IoError>
    {
        .ok(reader.value)
    }

    public static func consume(_ reader: MutRef<ArraySlice<UInt8>>, _ amount: Swift.UInt) throws(Panic) {
        let held = reader.value
        guard amount <= Swift.UInt(held.count) else {
            try Panics.raise(
                "range start index \(amount) out of range for slice of length \(held.count)",
                at: StdLocations.current.text.sliceBufReadConsume)
        }
        reader.value = held.dropFirst(Swift.Int(amount))
    }
}

/// The same readers of a slice that keeps where it lies, which what each read leaves does too.
public enum PlacedSliceRead: IoReadWitness, IoBufReadWitness {
    public typealias Bound0 = PlacedSliceRead
    public typealias Value = MutSlice<UInt8>

    /// The elements `reader` has left, where dropping some from the front leaves the rest in place.
    static func elements(_ reader: MutRef<Value>) -> MutRef<ArraySlice<UInt8>> {
        MutRef(
            get: { reader.value.shared },
            set: { (left: ArraySlice<UInt8>) in
                let held = reader.value
                reader.value = held.window((held.count - left.count)..<held.count)
            })
    }

    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try SliceRead.readBuf(elements(reader), buf, cursor)
    }

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try SliceRead.read(elements(reader), buf)
    }

    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try SliceRead.readVectored(elements(reader), buffers)
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool { true }

    public static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try SliceRead.readExact(elements(reader), buf)
    }

    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try SliceRead.readToEnd(elements(reader), buf)
    }

    public static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try SliceRead.readToString(elements(reader), buf)
    }

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        try SliceRead.fillBuf(elements(reader))
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        try SliceRead.consume(elements(reader), amount)
    }
}

/// `io::Cursor<T>`: what it holds and the place it reads from. An object, so a `&mut` of one is
/// the cursor itself.
public final class Cursor<Element> {
    public var inner: Element
    public var pos: Swift.UInt64

    public init(_ inner: Element) {
        self.inner = inner
        pos = 0
    }

    init(_ inner: Element, pos: Swift.UInt64) {
        self.inner = inner
        self.pos = pos
    }

    /// `mem::replace` of the cursor a `&mut` is, and an assignment through one.
    public func replace(with other: Cursor<Element>) -> Cursor<Element> {
        let old = Cursor(inner, pos: pos)
        (inner, pos) = (other.inner, other.pos)
        return old
    }

    /// `mem::swap` of two cursors.
    public func swap(with other: Cursor<Element>) {
        if self === other { return }
        Swift.swap(&inner, &other.inner)
        Swift.swap(&pos, &other.pos)
    }

    public func position() -> Swift.UInt64 { pos }
    public func setPosition(_ pos: Swift.UInt64) { self.pos = pos }
    public func getRef() -> Element { inner }
    /// `get_mut` of a cursor of what is no object: the place of what it holds.
    public func getMut() -> MutRef<Element> { MutRef(get: { self.inner }, set: { value in self.inner = value }) }
    public func intoInner() -> Element { inner }
}

/// What is left of what a cursor holds, read by its `as_ref` once: from its place, or nothing past
/// the end.
func remaining<Viewing: AsRefWitness>(_ cursor: Cursor<Viewing.Value>, _ viewing: Viewing.Type) throws(Panic)
    -> ArraySlice<UInt8> where Viewing.Target == ArraySlice<UInt8>
{
    let bytes = try Viewing.asRef(cursor.inner)
    let start = cursor.pos < Swift.UInt64(bytes.count) ? Swift.Int(cursor.pos) : bytes.count
    return bytes.dropFirst(start)
}

/// `impl<T: AsRef<[u8]>> Read for Cursor<T>`, `BufRead` and `Seek`: what is left, by one call of
/// what it holds' `as_ref` an operation, read as a slice reads it. Its place moves as Rust's,
/// wrapping, as the standard library is built.
public enum CursorRead<Viewing: AsRefWitness>: IoReadWitness, IoBufReadWitness, IoSeekWitness
where Viewing.Target == ArraySlice<UInt8> {
    public typealias Value = Cursor<Viewing.Value>
    public typealias Bound0 = CursorRead<Viewing>

    /// Read into the cursor as it is, which stays as initialized as it was.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try read(reader, buf)
    }

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let cursor = reader.value
        var slice = try remaining(cursor, Viewing.self)
        let place = MutRef(get: { slice }, set: { value in slice = value })
        let read = try SliceRead.read(place, buf)
        if case .ok(let count) = read { cursor.pos &+= Swift.UInt64(count) }
        return read
    }

    /// Each buffer read into in turn until one is not filled.
    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        var read: Swift.UInt = 0
        for index in 0..<buffers.count {
            let buffer = buffers[index]
            guard case .ok(let count) = try self.read(reader, buffer) else { break }
            read += count
            if count < Swift.UInt(buffer.count) { break }
        }
        return .ok(read)
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool { true }

    /// Past the end on failure, which reads what it holds again for its length.
    public static func readExact(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let cursor = reader.value
        var slice = try remaining(cursor, Viewing.self)
        let place = MutRef(get: { slice }, set: { value in slice = value })
        let read = try SliceRead.readExact(place, buf)
        switch read {
        case .ok: cursor.pos &+= Swift.UInt64(buf.count)
        case .err: cursor.pos = Swift.UInt64(try Viewing.asRef(cursor.inner).count)
        }
        return read
    }

    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let cursor = reader.value
        let content = try remaining(cursor, Viewing.self)
        try buf.reserve(Swift.UInt(content.count))
        buf.elements.append(contentsOf: content)
        cursor.pos &+= Swift.UInt64(content.count)
        return .ok(Swift.UInt(content.count))
    }

    /// Nothing is read where what is left is not UTF-8.
    public static func readToString(_ reader: MutRef<Value>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let cursor = reader.value
        let content = try remaining(cursor, Viewing.self)
        if Str.utf8Error(content) != nil { return .err(IoError.invalidUtf8) }
        return try IoReads.appendToString(buf) { (bytes: Vec<UInt8>) throws(Panic) in
            try bytes.reserve(Swift.UInt(content.count))
            bytes.elements.append(contentsOf: content)
            cursor.pos &+= Swift.UInt64(content.count)
            return .ok(Swift.UInt(content.count))
        }
    }

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        .ok(try remaining(reader.value, Viewing.self))
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        reader.value.pos &+= Swift.UInt64(amount)
    }

    public static func seek(_ stream: MutRef<Value>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let cursor = stream.value
        let base: Swift.UInt64
        let offset: Swift.Int64
        switch from {
        case .Start(let position):
            cursor.pos = position
            return .ok(position)
        case .End(let moved):
            base = Swift.UInt64(try Viewing.asRef(cursor.inner).count)
            offset = moved
        case .Current(let moved):
            base = cursor.pos
            offset = moved
        }
        let moved: Swift.UInt64?
        if offset >= 0 {
            let (sum, overflow) = base.addingReportingOverflow(Swift.UInt64(offset))
            moved = overflow ? nil : sum
        } else {
            let distance = offset.magnitude
            moved = distance > base ? nil : base - distance
        }
        guard let moved else {
            return .err(IoError(kind: "InvalidInput", message: "invalid seek to a negative or overflowing position"))
        }
        cursor.pos = moved
        return .ok(moved)
    }

    public static func streamPosition(_ stream: MutRef<Value>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        .ok(stream.value.pos)
    }
}

/// `Write` of a cursor of a vector, or of a `&mut` of one: the bytes written at its place, the
/// vector grown and padded with zeros up to the place first, as `vec_write_all` does.
public enum CursorVecWrite: IoWriteWitness {
    public typealias Value = Cursor<Vec<UInt8>>

    public static func write(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        switch try writeAll(writer, bytes) {
        case .ok: return .ok(Swift.UInt(bytes.count))
        case .err(let error): return .err(error)
        }
    }

    public static func flush(_ writer: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> { .ok(()) }

    public static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let cursor = writer.value
        let vec = cursor.inner
        guard cursor.pos <= Swift.UInt64(Swift.Int.max) else {
            return .err(IoError(kind: "InvalidInput", message: "cursor position exceeds maximum possible vector length"))
        }
        let pos = Swift.Int(cursor.pos)
        let desired = pos.addingReportingOverflow(bytes.count)
        let wanted = desired.overflow ? Swift.Int.max : desired.partialValue
        if Swift.UInt(wanted) > vec.capacity { try vec.reserve(Swift.UInt(wanted - vec.elements.count)) }
        if pos > vec.elements.count {
            vec.elements.append(contentsOf: [UInt8](repeating: 0, count: pos - vec.elements.count))
        }
        for (offset, byte) in bytes.enumerated() {
            if pos + offset < vec.elements.count {
                vec.elements[pos + offset] = byte
            } else {
                vec.elements.append(byte)
            }
        }
        cursor.pos += Swift.UInt64(bytes.count)
        return .ok(())
    }

    /// Every buffer written at the place once room for all of them is reserved: the bytes they
    /// hold, as one write.
    public static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let joined = ArraySlice(buffers.joined())
        return try write(writer, joined)
    }

    public static func isWriteVectored(_ writer: Value) -> Swift.Bool { true }

    public static func writeAllVectored(_ writer: MutRef<Value>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try writeAll(writer, ArraySlice(buffers.shared.joined()))
    }
}

/// What a cursor that writes in place holds: a mutable slice, an array or a boxed slice, whose
/// bytes are changed where they are.
public protocol CursorPlace {
    associatedtype Value
    static func count(_ value: Value) -> Swift.Int
    static func set(_ value: inout Value, _ index: Swift.Int, _ byte: UInt8)
}

public enum MutSlicePlace: CursorPlace {
    public static func count(_ value: MutSlice<UInt8>) -> Swift.Int { value.count }
    public static func set(_ value: inout MutSlice<UInt8>, _ index: Swift.Int, _ byte: UInt8) { value[index] = byte }
}

public enum ArrayPlace: CursorPlace {
    public static func count(_ value: [UInt8]) -> Swift.Int { value.count }
    public static func set(_ value: inout [UInt8], _ index: Swift.Int, _ byte: UInt8) { value[index] = byte }
}

public enum BoxSlicePlace: CursorPlace {
    public static func count(_ value: Box<ArraySlice<UInt8>>) -> Swift.Int { value.value.count }
    public static func set(_ value: inout Box<ArraySlice<UInt8>>, _ index: Swift.Int, _ byte: UInt8) {
        value.value[value.value.startIndex + index] = byte
    }
}

/// `Write` of a cursor that writes in place: what fits from its place, which never grows,
/// `write_all` failing where it does not all fit.
public enum CursorPlaceWrite<Placed: CursorPlace>: IoWriteWitness {
    public typealias Value = Cursor<Placed.Value>

    static func written(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) -> Swift.Int {
        let cursor = writer.value
        let total = Placed.count(cursor.inner)
        let pos = cursor.pos < Swift.UInt64(total) ? Swift.Int(cursor.pos) : total
        let amount = Swift.min(bytes.count, total - pos)
        for (offset, byte) in bytes.prefix(amount).enumerated() { Placed.set(&cursor.inner, pos + offset, byte) }
        cursor.pos += Swift.UInt64(amount)
        return amount
    }

    public static func write(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        .ok(Swift.UInt(written(writer, bytes)))
    }

    public static func flush(_ writer: MutRef<Value>) throws(Panic) -> RustResult<(), IoError> { .ok(()) }

    public static func writeAll(_ writer: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        written(writer, bytes) < bytes.count ? .err(IoError.writeAllEof) : .ok(())
    }

    /// Each buffer written in turn until one does not fit whole.
    public static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        var total = 0
        for buffer in buffers {
            let taken = written(writer, buffer)
            total += taken
            if taken < buffer.count { break }
        }
        return .ok(Swift.UInt(total))
    }

    public static func isWriteVectored(_ writer: Value) -> Swift.Bool { true }

    public static func writeAllVectored(_ writer: MutRef<Value>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try IoSlices.eachWrittenWhole(buffers) { (buffer: ArraySlice<UInt8>) throws(Panic) in
            .ok(Swift.UInt(written(writer, buffer)))
        }
    }
}

// The iterators a reader's `bytes`, `lines` and `split` give, and `io::copy` and
// `io::read_to_string`.

/// `io::Bytes<R>`: a byte at a time, `Interrupted` tried again. Generic at the reader, whose
/// `read` it keeps, so its `Debug` is named by the reader's alone.
public final class IoBytes<Reader>: Iter<RustResult<UInt8, IoError>> {
    var reader: Reader
    var dropReader: ((Reader) throws(Panic) -> Void)?
    let read: (MutRef<Reader>, MutSlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    let hint: (Reader) -> SizeHint

    /// Its `size_hint` is the reader's `SizeHint`, which `hinting` gives.
    public init<Reading: IoReadWitness, Hinting: ReaderSizeHint>(
        _ reader: Reader, _ reading: Reading.Type, _ hinting: Hinting.Type
    ) where Reading.Value == Reader, Hinting.Value == Reader {
        self.reader = reader
        read = { (place: MutRef<Reader>, buf: MutSlice<UInt8>) throws(Panic) in try Reading.read(place, buf) }
        hint = { (held: Reader) in (Hinting.lowerBound(held), Hinting.upperBound(held)) }
    }

    init(
        reader: Reader, dropReader: ((Reader) throws(Panic) -> Void)?,
        read: @escaping (MutRef<Reader>, MutSlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>,
        hint: @escaping (Reader) -> SizeHint
    ) {
        self.reader = reader
        self.dropReader = dropReader
        self.read = read
        self.hint = hint
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { hint(reader) }

    /// The iterator, dropping the reader it holds with `drop` as its Rust type's field drops it.
    public func droppingReader(_ drop: @escaping (Reader) throws(Panic) -> Void) -> Self {
        dropReader = drop
        return self
    }

    override func dropImpl() throws(Panic) {
        try dropReader?(reader)
    }

    override func nextImpl() throws(Panic) -> RustResult<UInt8, IoError>? {
        let byte = Vec<UInt8>(elements: [0], growth: .bytes, cap: 1)
        let place = MutRef(get: { self.reader }, set: { value in self.reader = value })
        while true {
            switch try read(place, MutSlice(vector: byte)) {
            case .ok(let count): return count == 0 ? nil : .ok(byte.elements[0])
            case .err(let error):
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
        }
    }

    /// `#[derive(Debug)]`: `Bytes { inner: .. }`.
    public enum Debug<Inner: DebugWitness>: DebugWitness where Inner.Value == Reader {
        public typealias Value = IoBytes<Reader>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(formatter, Str("Bytes"), [(Str("inner"), debugValue(value.reader, Inner.self))])
        }
    }
}

/// `io::Lines<B>`: each line, without its `\n` or `\r\n`, a new string each.
public final class IoLines<Reader>: Iter<RustResult<RustString, IoError>> {
    var reader: Reader
    var dropReader: ((Reader) throws(Panic) -> Void)?
    let readLine: (MutRef<Reader>, RustString) throws(Panic) -> RustResult<Swift.UInt, IoError>

    public init<Reading: IoBufReadWitness>(_ reader: Reader, _ reading: Reading.Type) where Reading.Value == Reader {
        self.reader = reader
        readLine = { (place: MutRef<Reader>, line: RustString) throws(Panic) in try Reading.readLine(place, line) }
    }

    init(
        reader: Reader, dropReader: ((Reader) throws(Panic) -> Void)?,
        readLine: @escaping (MutRef<Reader>, RustString) throws(Panic) -> RustResult<Swift.UInt, IoError>
    ) {
        self.reader = reader
        self.dropReader = dropReader
        self.readLine = readLine
    }

    /// The iterator, dropping the reader it holds with `drop` as its Rust type's field drops it.
    public func droppingReader(_ drop: @escaping (Reader) throws(Panic) -> Void) -> Self {
        dropReader = drop
        return self
    }

    override func dropImpl() throws(Panic) {
        try dropReader?(reader)
    }

    override func nextImpl() throws(Panic) -> RustResult<RustString, IoError>? {
        let line = RustString(bytes: [], cap: 0)
        let place = MutRef(get: { self.reader }, set: { value in self.reader = value })
        switch try readLine(place, line) {
        case .ok(let count):
            if count == 0 { return nil }
            if line.bytes.last == 0x0a {
                line.bytes.removeLast()
                if line.bytes.last == 0x0d { line.bytes.removeLast() }
            }
            return .ok(line)
        case .err(let error): return .err(error)
        }
    }

    /// `#[derive(Debug)]`: `Lines { buf: .. }`.
    public enum Debug<Inner: DebugWitness>: DebugWitness where Inner.Value == Reader {
        public typealias Value = IoLines<Reader>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(formatter, Str("Lines"), [(Str("buf"), debugValue(value.reader, Inner.self))])
        }
    }
}

/// `io::Split<B>`: each run of bytes before the delimiter.
public final class IoSplit<Reader>: Iter<RustResult<Vec<UInt8>, IoError>> {
    var reader: Reader
    var dropReader: ((Reader) throws(Panic) -> Void)?
    let delimiter: UInt8
    let readUntil: (MutRef<Reader>, UInt8, Vec<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>

    public init<Reading: IoBufReadWitness>(_ reader: Reader, _ reading: Reading.Type, _ delimiter: UInt8)
    where Reading.Value == Reader {
        self.reader = reader
        self.delimiter = delimiter
        readUntil = { (place: MutRef<Reader>, byte: UInt8, run: Vec<UInt8>) throws(Panic) in
            try Reading.readUntil(place, byte, run)
        }
    }

    init(
        reader: Reader, dropReader: ((Reader) throws(Panic) -> Void)?, delimiter: UInt8,
        readUntil: @escaping (MutRef<Reader>, UInt8, Vec<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    ) {
        self.reader = reader
        self.dropReader = dropReader
        self.delimiter = delimiter
        self.readUntil = readUntil
    }

    /// The iterator, dropping the reader it holds with `drop` as its Rust type's field drops it.
    public func droppingReader(_ drop: @escaping (Reader) throws(Panic) -> Void) -> Self {
        dropReader = drop
        return self
    }

    override func dropImpl() throws(Panic) {
        try dropReader?(reader)
    }

    override func nextImpl() throws(Panic) -> RustResult<Vec<UInt8>, IoError>? {
        let run = Vec<UInt8>(elements: [], growth: .bytes, cap: 0)
        let place = MutRef(get: { self.reader }, set: { value in self.reader = value })
        switch try readUntil(place, delimiter, run) {
        case .ok(let count):
            if count == 0 { return nil }
            if run.elements.last == delimiter { run.elements.removeLast() }
            return .ok(run)
        case .err(let error): return .err(error)
        }
    }

    /// `#[derive(Debug)]`: `Split { buf: .., delim: .. }`.
    public enum Debug<Inner: DebugWitness>: DebugWitness where Inner.Value == Reader {
        public typealias Value = IoSplit<Reader>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Split"),
                [
                    (Str("buf"), debugValue(value.reader, Inner.self)),
                    (Str("delim"), debugValue(value.delimiter, Integer<UInt8>.Debug.self)),
                ])
        }
    }
}
extension IoReads {
    /// `io::read_to_string`: every byte the reader gives, as a string where it is UTF-8.
    public static func readToString<Reading: IoReadWitness>(
        _ reader: Reading.Value, _ reading: Reading.Type
    ) throws(Panic) -> RustResult<RustString, IoError> {
        var held = reader
        let place = MutRef(get: { held }, set: { value in held = value })
        let text = RustString(bytes: [], cap: 0)
        switch try Reading.readToString(place, text) {
        case .ok: return .ok(text)
        case .err(let error): return .err(error)
        }
    }
}

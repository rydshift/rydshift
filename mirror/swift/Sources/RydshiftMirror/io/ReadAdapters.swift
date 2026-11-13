/// The standard library's adapters of a reader: `Take` and `Chain`, the iterators `bytes`,
/// `lines` and `split` give, and `io::copy` and `io::read_to_string`.

/// `io::Take<T>`: a reader read up to `limit` more bytes of the `len` it was made with.
public final class IoTake<T> {
    public var inner: T
    public var len: Swift.UInt64
    public var limit: Swift.UInt64

    public init(_ inner: T, _ limit: Swift.UInt64) {
        self.inner = inner
        len = limit
        self.limit = limit
    }

    init(_ inner: T, len: Swift.UInt64, limit: Swift.UInt64) {
        self.inner = inner
        self.len = len
        self.limit = limit
    }

    /// The bytes it read so far.
    public func position() -> Swift.UInt64 { len - limit }

    public func setLimit(_ limit: Swift.UInt64) {
        len = limit
        self.limit = limit
    }

    public func getRef() -> T { inner }
    public func intoInner() -> T { inner }

    /// `get_mut` of an adapter of what is no object: the place of what it holds.
    public func getMut() -> MutRef<T> { MutRef(get: { self.inner }, set: { self.inner = $0 }) }

    /// `mem::replace` of the adapter a `&mut` is, and an assignment through one.
    public func replace(with other: IoTake<T>) -> IoTake<T> {
        let old = IoTake(inner, len: len, limit: limit)
        (inner, len, limit) = (other.inner, other.len, other.limit)
        return old
    }

    /// `mem::swap` of two adapters.
    public func swap(with other: IoTake<T>) {
        if self === other { return }
        Swift.swap(&inner, &other.inner)
        Swift.swap(&len, &other.len)
        Swift.swap(&limit, &other.limit)
    }
}

public enum TakeRead<Inner: IoReadWitness>: IoReadWitness {
    public typealias Value = IoTake<Inner.Value>

    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let take = reader.value
        if take.limit == 0 { return .ok(0) }
        let inner = MutRef(get: { take.inner }, set: { take.inner = $0 })
        if take.limit >= Swift.UInt64(buf.count) {
            let read = try Inner.readBuf(inner, buf, cursor)
            if case .ok(let count) = read { take.limit -= Swift.UInt64(count) }
            return read
        }
        // Read into the bytes up to the limit; where that initializes them, the rest of the cursor
        // is zeroed too, so it is initialized whole.
        let limit = Swift.Int(take.limit)
        let wasInit = cursor.initialized
        let limited = ReadCursor(wasInit)
        let read = try Inner.readBuf(inner, buf.rest(0, buf.count - limit), limited)
        if limited.initialized && !wasInit {
            for index in limit..<buf.count { buf[index] = 0 }
            cursor.initialized = true
        }
        if case .ok(let count) = read { take.limit -= Swift.UInt64(count) }
        return read
    }

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let take = reader.value
        if take.limit == 0 { return .ok(0) }
        let max = take.limit < Swift.UInt64(buf.count) ? Swift.Int(take.limit) : buf.count
        let inner = MutRef(get: { take.inner }, set: { take.inner = $0 })
        let read = try Inner.read(inner, buf.rest(0, buf.count - max))
        if case .ok(let count) = read {
            guard Swift.UInt64(count) <= take.limit else {
                try Panics.raise("number of read bytes exceeds limit", at: StdLocations.current.text.ioTakeLimit)
            }
            take.limit -= Swift.UInt64(count)
        }
        return read
    }
}

/// `io::Chain<T, U>`: the first reader, then the second once the first has given everything.
public final class IoChain<T, U> {
    public var first: T
    public var second: U
    public var doneFirst: Swift.Bool

    public init(_ first: T, _ second: U) {
        self.first = first
        self.second = second
        doneFirst = false
    }

    public func getRef() -> (T, U) { (first, second) }
    public func intoInner() -> (T, U) { (first, second) }

    /// `get_mut`: the place of each it holds, but where it is an object, which is its own place.
    public func getMut() -> (MutRef<T>, MutRef<U>) { (firstPlace(), secondPlace()) }
    public func getMutHeldFirst() -> (T, MutRef<U>) { (first, secondPlace()) }
    public func getMutHeldSecond() -> (MutRef<T>, U) { (firstPlace(), second) }

    func firstPlace() -> MutRef<T> { MutRef(get: { self.first }, set: { self.first = $0 }) }
    func secondPlace() -> MutRef<U> { MutRef(get: { self.second }, set: { self.second = $0 }) }

    /// `mem::replace` of the adapter a `&mut` is, and an assignment through one.
    public func replace(with other: IoChain<T, U>) -> IoChain<T, U> {
        let old = IoChain(first, second)
        old.doneFirst = doneFirst
        (first, second, doneFirst) = (other.first, other.second, other.doneFirst)
        return old
    }

    /// `mem::swap` of two adapters.
    public func swap(with other: IoChain<T, U>) {
        if self === other { return }
        Swift.swap(&first, &other.first)
        Swift.swap(&second, &other.second)
        Swift.swap(&doneFirst, &other.doneFirst)
    }
}

/// `impl<T: BufRead> BufRead for Take<T>`: what the reader buffers, up to the limit.
public enum TakeBufRead<Inner: IoBufReadWitness>: IoBufReadWitness {
    public typealias Value = IoTake<Inner.Value>
    public typealias Bound0 = TakeRead<Inner.Bound0>

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        let take = reader.value
        if take.limit == 0 { return .ok([]) }
        let inner = MutRef(get: { take.inner }, set: { take.inner = $0 })
        switch try Inner.fillBuf(inner) {
        case .ok(let buf):
            let cap = take.limit < Swift.UInt64(buf.count) ? Swift.Int(take.limit) : buf.count
            return .ok(buf.prefix(cap))
        case .err(let error): return .err(error)
        }
    }

    /// An amount past the limit consumes only up to it, so a caller cannot reset the limit.
    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        let take = reader.value
        let consumed = Swift.UInt64(amount) < take.limit ? Swift.UInt64(amount) : take.limit
        take.limit -= consumed
        let inner = MutRef(get: { take.inner }, set: { take.inner = $0 })
        try Inner.consume(inner, Swift.UInt(consumed))
    }
}

/// `impl<T: Seek> Seek for Take<T>`: a place within the `len` it was made with, reached by
/// relative seeks of what it holds.
public enum TakeSeek<Inner: IoSeekWitness>: IoSeekWitness {
    public typealias Value = IoTake<Inner.Value>

    static var invalidInput: IoError { IoError.fromKind("InvalidInput") }

    static func added(_ position: Swift.UInt64, _ offset: Swift.Int64) -> Swift.UInt64? {
        if offset >= 0 {
            let (sum, overflow) = position.addingReportingOverflow(Swift.UInt64(offset))
            return overflow ? nil : sum
        }
        let magnitude = offset.magnitude
        return magnitude > position ? nil : position - magnitude
    }

    public static func seek(_ stream: MutRef<Value>, _ from: SeekFrom) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        let take = stream.value
        let wanted: Swift.UInt64?
        switch from {
        case .Start(let offset): wanted = offset
        case .Current(let offset): wanted = added(take.position(), offset)
        case .End(let offset): wanted = added(take.len, offset)
        }
        guard let position = wanted, position <= take.len else { return .err(invalidInput) }
        let inner = MutRef(get: { take.inner }, set: { take.inner = $0 })
        while position != take.position() {
            let current = take.position()
            let difference = position > current ? position - current : current - position
            let offset: Swift.Int64
            let reached: Swift.Bool
            if position > current {
                reached = difference <= Swift.UInt64(Swift.Int64.max)
                offset = reached ? Swift.Int64(difference) : Swift.Int64.max
            } else {
                reached = difference <= Swift.Int64.min.magnitude
                offset = reached ? Swift.Int64(truncatingIfNeeded: 0 &- difference) : Swift.Int64.min
            }
            if case .err(let error) = try Inner.seekRelative(inner, offset) { return .err(error) }
            take.limit = take.limit &- Swift.UInt64(bitPattern: offset)
            if reached { break }
        }
        return .ok(position)
    }

    public static func streamPosition(_ stream: MutRef<Value>) throws(Panic) -> RustResult<Swift.UInt64, IoError> {
        .ok(stream.value.position())
    }

    public static func seekRelative(_ stream: MutRef<Value>, _ offset: Swift.Int64) throws(Panic)
        -> RustResult<(), IoError>
    {
        let take = stream.value
        guard let position = added(take.position(), offset), position <= take.len else { return .err(invalidInput) }
        let inner = MutRef(get: { take.inner }, set: { take.inner = $0 })
        if case .err(let error) = try Inner.seekRelative(inner, offset) { return .err(error) }
        take.limit = take.limit &- Swift.UInt64(bitPattern: offset)
        return .ok(())
    }
}

public enum ChainRead<First: IoReadWitness, Second: IoReadWitness>: IoReadWitness {
    public typealias Value = IoChain<First.Value, Second.Value>

    /// The first reader's, until it writes nothing into a cursor with room, then the second's into
    /// the same cursor, as initialized as the first left it.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        if buf.count == 0 { return .ok(0) }
        let chain = reader.value
        if !chain.doneFirst {
            let first = MutRef(get: { chain.first }, set: { chain.first = $0 })
            let read = try First.readBuf(first, buf, cursor)
            guard case .ok(0) = read else { return read }
            chain.doneFirst = true
        }
        let second = MutRef(get: { chain.second }, set: { chain.second = $0 })
        return try Second.readBuf(second, buf, cursor)
    }

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let chain = reader.value
        if !chain.doneFirst {
            let first = MutRef(get: { chain.first }, set: { chain.first = $0 })
            let read = try First.read(first, buf)
            switch read {
            case .ok(let count):
                if count == 0 && buf.count != 0 { chain.doneFirst = true } else { return read }
            case .err: return read
            }
        }
        let second = MutRef(get: { chain.second }, set: { chain.second = $0 })
        return try Second.read(second, buf)
    }

    /// The first reader's, until it reads nothing into buffers that hold a byte.
    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let chain = reader.value
        if !chain.doneFirst {
            let first = MutRef(get: { chain.first }, set: { chain.first = $0 })
            let read = try First.readVectored(first, buffers)
            switch read {
            case .ok(let count):
                let holding = (0..<buffers.count).contains { buffers[$0].count > 0 }
                if count == 0 && holding { chain.doneFirst = true } else { return read }
            case .err: return read
            }
        }
        let second = MutRef(get: { chain.second }, set: { chain.second = $0 })
        return try Second.readVectored(second, buffers)
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool {
        First.isReadVectored(reader.first) || Second.isReadVectored(reader.second)
    }

    public static func readToEnd(_ reader: MutRef<Value>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let chain = reader.value
        var read: Swift.UInt = 0
        if !chain.doneFirst {
            let first = MutRef(get: { chain.first }, set: { chain.first = $0 })
            switch try First.readToEnd(first, buf) {
            case .ok(let count): read += count
            case .err(let error): return .err(error)
            }
            chain.doneFirst = true
        }
        let second = MutRef(get: { chain.second }, set: { chain.second = $0 })
        switch try Second.readToEnd(second, buf) {
        case .ok(let count): return .ok(read + count)
        case .err(let error): return .err(error)
        }
    }
}

/// `impl<T: BufRead, U: BufRead> BufRead for Chain<T, U>`: the first's buffer until it is empty,
/// then the second's. `read_line` is the default, as a character may be split between them.
public enum ChainBufRead<First: IoBufReadWitness, Second: IoBufReadWitness>: IoBufReadWitness {
    public typealias Value = IoChain<First.Value, Second.Value>
    public typealias Bound0 = ChainRead<First.Bound0, Second.Bound0>

    public static func fillBuf(_ reader: MutRef<Value>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        let chain = reader.value
        if !chain.doneFirst {
            let first = MutRef(get: { chain.first }, set: { chain.first = $0 })
            switch try First.fillBuf(first) {
            case .ok(let buf):
                if buf.isEmpty { chain.doneFirst = true } else { return .ok(buf) }
            case .err(let error): return .err(error)
            }
        }
        let second = MutRef(get: { chain.second }, set: { chain.second = $0 })
        return try Second.fillBuf(second)
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        let chain = reader.value
        if !chain.doneFirst {
            try First.consume(MutRef(get: { chain.first }, set: { chain.first = $0 }), amount)
        } else {
            try Second.consume(MutRef(get: { chain.second }, set: { chain.second = $0 }), amount)
        }
    }

    public static func readUntil(_ reader: MutRef<Value>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let chain = reader.value
        var read: Swift.UInt = 0
        if !chain.doneFirst {
            switch try First.readUntil(MutRef(get: { chain.first }, set: { chain.first = $0 }), byte, buf) {
            case .ok(let count):
                read += count
                if buf.elements.last == byte && count != 0 { return .ok(read) }
                chain.doneFirst = true
            case .err(let error): return .err(error)
            }
        }
        switch try Second.readUntil(MutRef(get: { chain.second }, set: { chain.second = $0 }), byte, buf) {
        case .ok(let count): return .ok(read + count)
        case .err(let error): return .err(error)
        }
    }
}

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
        let place = MutRef(get: { self.reader }, set: { self.reader = $0 })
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
        let place = MutRef(get: { self.reader }, set: { self.reader = $0 })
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
        let place = MutRef(get: { self.reader }, set: { self.reader = $0 })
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
        let place = MutRef(get: { held }, set: { held = $0 })
        let text = RustString(bytes: [], cap: 0)
        switch try Reading.readToString(place, text) {
        case .ok: return .ok(text)
        case .err(let error): return .err(error)
        }
    }
}

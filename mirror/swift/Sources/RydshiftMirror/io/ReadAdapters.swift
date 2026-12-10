/// The standard library's adapters of a reader: `Take` and `Chain`, with their witnesses of
/// `Read`, `BufRead` and `Seek`.

/// `io::Take<T>`: a reader read up to `limit` more bytes of the `len` it was made with.
public final class IoTake<Element> {
    public var inner: Element
    public var len: Swift.UInt64
    public var limit: Swift.UInt64

    public init(_ inner: Element, _ limit: Swift.UInt64) {
        self.inner = inner
        len = limit
        self.limit = limit
    }

    init(_ inner: Element, len: Swift.UInt64, limit: Swift.UInt64) {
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

    public func getRef() -> Element { inner }
    public func intoInner() -> Element { inner }

    /// `get_mut` of an adapter of what is no object: the place of what it holds.
    public func getMut() -> MutRef<Element> { MutRef(get: { self.inner }, set: { value in self.inner = value }) }

    /// `mem::replace` of the adapter a `&mut` is, and an assignment through one.
    public func replace(with other: IoTake<Element>) -> IoTake<Element> {
        let old = IoTake(inner, len: len, limit: limit)
        (inner, len, limit) = (other.inner, other.len, other.limit)
        return old
    }

    /// `mem::swap` of two adapters.
    public func swap(with other: IoTake<Element>) {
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
        let inner = MutRef(get: { take.inner }, set: { value in take.inner = value })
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
        let inner = MutRef(get: { take.inner }, set: { value in take.inner = value })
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
public final class IoChain<Element, Output> {
    public var first: Element
    public var second: Output
    public var doneFirst: Swift.Bool

    public init(_ first: Element, _ second: Output) {
        self.first = first
        self.second = second
        doneFirst = false
    }

    init(_ first: Element, _ second: Output, doneFirst: Swift.Bool) {
        self.first = first
        self.second = second
        self.doneFirst = doneFirst
    }

    public func getRef() -> (Element, Output) { (first, second) }
    public func intoInner() -> (Element, Output) { (first, second) }

    /// `get_mut`: the place of each it holds, but where it is an object, which is its own place.
    public func getMut() -> (MutRef<Element>, MutRef<Output>) { (firstPlace(), secondPlace()) }
    public func getMutHeldFirst() -> (Element, MutRef<Output>) { (first, secondPlace()) }
    public func getMutHeldSecond() -> (MutRef<Element>, Output) { (firstPlace(), second) }

    func firstPlace() -> MutRef<Element> { MutRef(get: { self.first }, set: { value in self.first = value }) }
    func secondPlace() -> MutRef<Output> { MutRef(get: { self.second }, set: { value in self.second = value }) }

    /// `mem::replace` of the adapter a `&mut` is, and an assignment through one.
    public func replace(with other: IoChain<Element, Output>) -> IoChain<Element, Output> {
        let old = IoChain(first, second)
        old.doneFirst = doneFirst
        (first, second, doneFirst) = (other.first, other.second, other.doneFirst)
        return old
    }

    /// `mem::swap` of two adapters.
    public func swap(with other: IoChain<Element, Output>) {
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
        let inner = MutRef(get: { take.inner }, set: { value in take.inner = value })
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
        let inner = MutRef(get: { take.inner }, set: { value in take.inner = value })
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
        let inner = MutRef(get: { take.inner }, set: { value in take.inner = value })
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
        let inner = MutRef(get: { take.inner }, set: { value in take.inner = value })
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
            let first = MutRef(get: { chain.first }, set: { value in chain.first = value })
            let read = try First.readBuf(first, buf, cursor)
            guard case .ok(0) = read else { return read }
            chain.doneFirst = true
        }
        let second = MutRef(get: { chain.second }, set: { value in chain.second = value })
        return try Second.readBuf(second, buf, cursor)
    }

    public static func read(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let chain = reader.value
        if !chain.doneFirst {
            let first = MutRef(get: { chain.first }, set: { value in chain.first = value })
            let read = try First.read(first, buf)
            switch read {
            case .ok(let count):
                if count == 0 && buf.count != 0 { chain.doneFirst = true } else { return read }
            case .err: return read
            }
        }
        let second = MutRef(get: { chain.second }, set: { value in chain.second = value })
        return try Second.read(second, buf)
    }

    /// The first reader's, until it reads nothing into buffers that hold a byte.
    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let chain = reader.value
        if !chain.doneFirst {
            let first = MutRef(get: { chain.first }, set: { value in chain.first = value })
            let read = try First.readVectored(first, buffers)
            switch read {
            case .ok(let count):
                let holding = (0..<buffers.count).contains { value in buffers[value].count > 0 }
                if count == 0 && holding { chain.doneFirst = true } else { return read }
            case .err: return read
            }
        }
        let second = MutRef(get: { chain.second }, set: { value in chain.second = value })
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
            let first = MutRef(get: { chain.first }, set: { value in chain.first = value })
            switch try First.readToEnd(first, buf) {
            case .ok(let count): read += count
            case .err(let error): return .err(error)
            }
            chain.doneFirst = true
        }
        let second = MutRef(get: { chain.second }, set: { value in chain.second = value })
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
            let first = MutRef(get: { chain.first }, set: { value in chain.first = value })
            switch try First.fillBuf(first) {
            case .ok(let buf):
                if buf.isEmpty { chain.doneFirst = true } else { return .ok(buf) }
            case .err(let error): return .err(error)
            }
        }
        let second = MutRef(get: { chain.second }, set: { value in chain.second = value })
        return try Second.fillBuf(second)
    }

    public static func consume(_ reader: MutRef<Value>, _ amount: Swift.UInt) throws(Panic) {
        let chain = reader.value
        if !chain.doneFirst {
            try First.consume(MutRef(get: { chain.first }, set: { value in chain.first = value }), amount)
        } else {
            try Second.consume(MutRef(get: { chain.second }, set: { value in chain.second = value }), amount)
        }
    }

    public static func readUntil(_ reader: MutRef<Value>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let chain = reader.value
        var read: Swift.UInt = 0
        if !chain.doneFirst {
            switch try First.readUntil(MutRef(get: { chain.first }, set: { value in chain.first = value }), byte, buf) {
            case .ok(let count):
                read += count
                if buf.elements.last == byte && count != 0 { return .ok(read) }
                chain.doneFirst = true
            case .err(let error): return .err(error)
            }
        }
        switch try Second.readUntil(MutRef(get: { chain.second }, set: { value in chain.second = value }), byte, buf) {
        case .ok(let count): return .ok(read + count)
        case .err(let error): return .err(error)
        }
    }
}

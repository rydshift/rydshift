// `BorrowedBuf`, a buffer filled from its start that keeps whether the rest of it is initialized,
// and `BorrowedCursor`, what writes the part of one not yet filled, as Rust's
// `core::io::borrowed_buf` keeps them; and `read_buf` and `read_buf_exact` into a cursor.

/// `BorrowedBuf`: the elements it lends, how many of them are filled, and whether the rest is
/// initialized. One made of a slice of `MaybeUninit`s lends optionals, each holding its element
/// once one is written, as Swift holds a `MaybeUninit`.
public final class BorrowedBuf<Element> {
    enum Storage {
        case initialized(MutSlice<Element>)
        case uninitialized(MutSlice<Element?>)
    }

    let storage: Storage
    var filled: Swift.Int = 0
    var initialized: Swift.Bool

    init(_ storage: Storage, initialized: Swift.Bool) {
        self.storage = storage
        self.initialized = initialized
    }

    /// `From<&mut [T]>`: a buffer whose every element is initialized.
    public static func fromInit(_ slice: MutSlice<Element>) -> BorrowedBuf<Element> {
        BorrowedBuf(.initialized(slice), initialized: true)
    }

    /// `From<&mut [MaybeUninit<T>]>`: a buffer none of which is known to be initialized.
    public static func fromUninit(_ slice: MutSlice<Element?>) -> BorrowedBuf<Element> {
        BorrowedBuf(.uninitialized(slice), initialized: false)
    }

    /// `From<BorrowedCursor>`: the part the cursor's buffer has not filled, as a buffer of its own.
    public static func fromCursor(_ cursor: BorrowedCursor<Element>) -> BorrowedBuf<Element> {
        BorrowedBuf(cursor.buf.storage(from: cursor.buf.filled), initialized: cursor.buf.initialized)
    }

    /// How many elements it lends.
    var count: Swift.Int {
        switch storage {
        case .initialized(let slice): slice.count
        case .uninitialized(let slots): slots.count
        }
    }

    /// The storage of the elements from `start` on.
    func storage(from start: Swift.Int) -> Storage {
        switch storage {
        case .initialized(let slice): .initialized(slice.rest(start, 0))
        case .uninitialized(let slots): .uninitialized(slots.rest(start, 0))
        }
    }

    /// The elements from `start` on, before the last `suffix`, which hold values: a view that
    /// writes each into its optional where they are optionals.
    func values(_ start: Swift.Int, _ suffix: Swift.Int) -> MutSlice<Element> {
        switch storage {
        case .initialized(let slice):
            return slice.rest(start, suffix)
        case .uninitialized(let slots):
            let part = slots.rest(start, suffix)
            return MutSlice(array: MutRef(
                get: { part.shared.map(BorrowedBuf.held) },
                set: { (written: [Element]) in
                    for (index, value) in written.enumerated() { part[index] = value }
                }))
        }
    }

    /// The elements from `start` on as `MaybeUninit`s: optionals, each a value where the buffer
    /// holds its elements initialized.
    func slots(from start: Swift.Int) -> MutSlice<Element?> {
        switch storage {
        case .uninitialized(let slots):
            return slots.rest(start, 0)
        case .initialized(let slice):
            let part = slice.rest(start, 0)
            return MutSlice(array: MutRef(
                get: { part.shared.map { (value: Element) -> Element? in value } },
                set: { (written: [Element?]) in
                    for (index, slot) in written.enumerated() {
                        if let slot { part[index] = slot }
                    }
                }))
        }
    }

    /// The value of a slot the buffer has written, which it then holds.
    static func held(_ slot: Element?) -> Element {
        guard let slot else {
            fatalError("rydshift: a buffer read an element it had not written")
        }
        return slot
    }

    public func capacity() -> Swift.UInt { Swift.UInt(count) }
    public func len() -> Swift.UInt { Swift.UInt(filled) }
    public func isInit() -> Swift.Bool { initialized }

    /// `filled` and `into_filled`: the part filled.
    public func filledPart() -> ArraySlice<Element> {
        values(0, count - filled).shared
    }

    /// `filled_mut` and `into_filled_mut`: the part filled, lent mutably.
    public func filledMut() -> MutSlice<Element> {
        values(0, count - filled)
    }

    public func unfilled() -> BorrowedCursor<Element> { BorrowedCursor(self) }

    public func clear() -> BorrowedBuf<Element> {
        filled = 0
        return self
    }

    public func setInit() -> BorrowedBuf<Element> {
        initialized = true
        return self
    }

    /// `BorrowedBuf { init, filled, capacity }`, as Rust's writes it.
    public enum Debug: DebugWitness {
        public typealias Value = BorrowedBuf<Element>

        public static func fmt(_ value: BorrowedBuf<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let (initialized, filled, capacity) = (value.initialized, value.len(), value.capacity())
            return try Formatter.debugStruct(
                formatter, Str("BorrowedBuf"),
                [
                    (Str("init"), debugValue(initialized, Boolean.Debug.self)),
                    (Str("filled"), debugValue(filled, Integer<Swift.UInt>.Debug.self)),
                    (Str("capacity"), debugValue(capacity, Integer<Swift.UInt>.Debug.self)),
                ])
        }
    }
}

/// `BorrowedCursor`: what writes the part of `buf` not yet filled.
public final class BorrowedCursor<Element> {
    let buf: BorrowedBuf<Element>

    init(_ buf: BorrowedBuf<Element>) {
        self.buf = buf
    }

    /// `reborrow`: a cursor of the same buffer.
    public func reborrow() -> BorrowedCursor<Element> { BorrowedCursor(buf) }

    public func capacity() -> Swift.UInt { Swift.UInt(buf.count - buf.filled) }

    /// `written`: how much of the buffer is filled, as Rust's counts it.
    public func written() -> Swift.UInt { Swift.UInt(buf.filled) }

    public func isInit() -> Swift.Bool { buf.initialized }

    public func setInit() { buf.initialized = true }

    /// `as_mut`: the part not yet filled, as `MaybeUninit`s.
    public func asMut() -> MutSlice<Element?> { buf.slots(from: buf.filled) }

    /// `advance_checked`: `count` more filled, of what is known to be initialized.
    public func advanceChecked(_ count: Swift.UInt) throws(Panic) -> BorrowedCursor<Element> {
        let initUnfilled = buf.initialized ? capacity() : 0
        guard count <= initUnfilled else {
            try Panics.raise("assertion failed: n <= init_unfilled", at: StdLocations.current.text.ioReadBufAdvance)
        }
        buf.filled += Swift.Int(count)
        return self
    }

    public func advance(_ count: Swift.UInt) -> BorrowedCursor<Element> {
        buf.filled += Swift.Int(count)
        return self
    }

    /// `append`: `values` copied into the part not yet filled, which then is.
    public func append(_ values: ArraySlice<Element>) throws(Panic) {
        guard capacity() >= Swift.UInt(values.count) else {
            try Panics.raise(
                "assertion failed: self.capacity() >= buf.len()",
                at: StdLocations.current.text.borrowedCursorAppend)
        }
        let rest = buf.slots(from: buf.filled)
        for (index, value) in values.enumerated() { rest[index] = value }
        buf.filled += values.count
    }

    /// `with_unfilled_buf`: what `make` makes of a `&mut` of the part not filled as a buffer of
    /// its own, whose filling and initializing the cursor's buffer then takes on. A buffer it put
    /// in the place of that one is a panic.
    public func withUnfilledBuf<Made>(_ make: (MutRef<BorrowedBuf<Element>>) throws(Panic) -> Made) throws(Panic) -> Made {
        let lent = BorrowedBuf.fromCursor(self)
        var inner = lent
        let made = try make(MutRef(get: { inner }, set: { replaced in inner = replaced }))
        guard inner === lent else {
            try Panics.raise(
                "assertion failed: core::ptr::eq(prev_ptr, buf.buf)",
                at: StdLocations.current.text.borrowedCursorUnfilledBufReplaced)
        }
        buf.initialized = inner.initialized
        buf.filled += inner.filled
        return made
    }

    /// `ensure_init`: the part not yet filled, each element its `Default` where the buffer did not
    /// know it initialized.
    public func ensureInit<Made: DefaultWitness>(_ made: Made.Type) throws(Panic) -> MutSlice<Element>
        where Made.Value == Element
    {
        if !buf.initialized {
            let rest = buf.slots(from: buf.filled)
            for index in 0..<rest.count { rest[index] = try Made.default() }
            buf.initialized = true
        }
        return buf.values(buf.filled, 0)
    }

    /// `BorrowedCursor { buf: BorrowedBuf { .. } }`.
    public enum Debug: DebugWitness {
        public typealias Value = BorrowedCursor<Element>

        public static func fmt(_ value: BorrowedCursor<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("BorrowedCursor"),
                [(Str("buf"), debugValue(value.buf, BorrowedBuf<Element>.Debug.self))])
        }
    }
}

extension BorrowedCursor where Element == UInt8 {
    /// The bytes not yet filled, as a reader reads into them: the buffer's own where it holds
    /// them initialized, or a copy of them, zero where unwritten, written back once the read ends.
    func reading<Read>(_ read: (MutSlice<UInt8>, ReadCursor) throws(Panic) -> Read) throws(Panic) -> Read {
        let told = ReadCursor(buf.initialized)
        let made: Read
        switch buf.storage {
        case .initialized(let slice):
            made = try read(slice.rest(buf.filled, 0), told)
        case .uninitialized(let slots):
            let rest = slots.rest(buf.filled, 0)
            var bytes = rest.shared.map { (slot: UInt8?) -> UInt8 in slot ?? 0 }
            made = try read(MutSlice(array: MutRef(
                get: { bytes },
                set: { (written: [UInt8]) in bytes = written })), told)
            for (index, byte) in bytes.enumerated() { rest[index] = byte }
        }
        if told.initialized { buf.initialized = true }
        return made
    }
}

extension IoReadWitness {
    /// `read_buf`: as many bytes as the reader gives into what `cursor` has not filled.
    public static func readBuf(_ reader: MutRef<Value>, _ cursor: BorrowedCursor<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let read = try cursor.reading { (buf: MutSlice<UInt8>, told: ReadCursor) throws(Panic) in
            try readBuf(reader, buf, told)
        }
        switch read {
        case .ok(let count):
            cursor.buf.filled += Swift.Int(count)
            return .ok(())
        case .err(let error):
            return .err(error)
        }
    }

    /// `read_buf_exact`: reads until `cursor` has no room, an `UnexpectedEof` where a read fills
    /// none of it; an interrupted read is read again.
    public static func readBufExact(_ reader: MutRef<Value>, _ cursor: BorrowedCursor<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        while cursor.capacity() > 0 {
            let before = cursor.written()
            if case .err(let error) = try readBuf(reader, cursor) {
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
            if cursor.written() == before { return .err(IoError.readExactEof) }
        }
        return .ok(())
    }
}

/// `impl Read for VecDeque<u8>` and `impl BufRead for VecDeque<u8>`: what is read is the front
/// slice of the ring, which `drain(..n)` then removes, as Rust's does, so a read empties the deque
/// back to the start of its buffer.
public enum DequeRead: IoReadWitness, IoBufReadWitness {
    public typealias Value = VecDeque<UInt8>
    public typealias Bound0 = DequeRead

    /// Read into the cursor as it is, which stays as initialized as it was.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try read(reader, buf)
    }

    /// `drain(..amount)` of bytes, which nothing drops: what is left begins past them, or at the
    /// buffer's start where nothing is.
    static func drained(_ deque: VecDeque<UInt8>, _ amount: Swift.Int) {
        for index in 0..<amount { deque.ring[deque.slot(index)] = nil }
        if amount == deque.count {
            deque.head = 0
        } else if amount > 0 {
            deque.head = deque.slot(amount)
        }
        deque.count -= amount
    }

    public static func read(_ reader: MutRef<VecDeque<UInt8>>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let deque = reader.value
        let (front, _) = deque.asSlices()
        let amount = Swift.min(front.count, buf.count)
        for (offset, byte) in front.prefix(amount).enumerated() { buf[offset] = byte }
        drained(deque, amount)
        return .ok(Swift.UInt(amount))
    }

    /// From the front slice where it fills `buf`, then from the back one; the deque cleared where
    /// both together do not.
    public static func readExact(_ reader: MutRef<VecDeque<UInt8>>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        let deque = reader.value
        let (front, back) = deque.asSlices()
        guard buf.count <= front.count + back.count else {
            try deque.clear()
            return .err(IoError.readExactEof)
        }
        for (offset, byte) in (front + back).prefix(buf.count).enumerated() { buf[offset] = byte }
        drained(deque, buf.count)
        return .ok(())
    }

    /// Every byte, room for them reserved at once, the deque cleared.
    public static func readToEnd(_ reader: MutRef<VecDeque<UInt8>>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let deque = reader.value
        let length = deque.count
        try buf.reserve(Swift.UInt(length))
        let (front, back) = deque.asSlices()
        buf.elements.append(contentsOf: front)
        buf.elements.append(contentsOf: back)
        try deque.clear()
        return .ok(Swift.UInt(length))
    }

    /// `read_to_end` into the string's bytes, kept where they are UTF-8: the deque is cleared
    /// either way.
    public static func readToString(_ reader: MutRef<VecDeque<UInt8>>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try IoReads.appendToString(buf) { (bytes: Vec<UInt8>) throws(Panic) in try readToEnd(reader, bytes) }
    }

    public static func fillBuf(_ reader: MutRef<VecDeque<UInt8>>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        .ok(reader.value.asSlices().0)
    }

    /// `drain(..amount)`, which panics past the end as the drain's range does.
    public static func consume(_ reader: MutRef<VecDeque<UInt8>>, _ amount: Swift.UInt) throws(Panic) {
        let deque = reader.value
        guard amount <= deque.len else {
            try Panics.raise(
                "range end index \(amount) out of range for slice of length \(deque.len)",
                at: StdLocations.current.collections.vecDequeDrainRange)
        }
        drained(deque, Swift.Int(amount))
    }
}

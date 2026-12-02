/// `str::chars`: the characters of UTF-8 text, from either end.
public final class Chars: Iter<Unicode.Scalar> {
    var bytes: ArraySlice<UInt8>
    var front: Swift.Int
    var back: Swift.Int

    public init(_ text: Str) {
        bytes = text.bytes
        front = text.bytes.startIndex
        back = text.bytes.endIndex
    }

    /// A clone's: the bytes `original` has left.
    init(as original: Chars) {
        bytes = original.bytes
        front = original.front
        back = original.back
    }

    /// How many bytes the UTF-8 of a character is, by its first.
    static func width(_ lead: UInt8) -> Swift.Int {
        lead < 0x80 ? 1 : lead < 0xE0 ? 2 : lead < 0xF0 ? 3 : 4
    }

    /// The character whose UTF-8 is the `width` bytes of `bytes` from `start`.
    static func scalar<Bytes: RandomAccessCollection>(
        _ bytes: Bytes, _ start: Swift.Int, _ width: Swift.Int
    ) -> Unicode.Scalar where Bytes.Element == UInt8, Bytes.Index == Swift.Int {
        let lead = UInt32(bytes[start])
        var value: UInt32
        switch width {
        case 1: value = lead
        case 2: value = lead & 0x1F
        case 3: value = lead & 0x0F
        default: value = lead & 0x07
        }
        for offset in 1..<width {
            value = value << 6 | UInt32(bytes[start + offset] & 0x3F)
        }
        // Text a `str` holds is UTF-8, whose every sequence is a scalar value.
        guard let character = Unicode.Scalar(value) else {
            fatalError("a `str` that is not UTF-8")
        }
        return character
    }

    override func nextImpl() throws(Panic) -> Unicode.Scalar? {
        guard front < back else { return nil }
        let width = Chars.width(bytes[front])
        defer { front += width }
        return Chars.scalar(bytes, front, width)
    }

    override func nextBackImpl() throws(Panic) -> Unicode.Scalar? {
        guard front < back else { return nil }
        var start = back - 1
        while bytes[start] & 0xC0 == 0x80 { start -= 1 }
        let width = back - start
        back = start
        return Chars.scalar(bytes, start, width)
    }

    /// `as_str`: the text of the characters it has left, from either end.
    public func asStr() -> Str {
        Str(bytes: bytes[front..<back])
    }

    /// The bytes it has left, Rust's `self.iter.len()`.
    var remaining: Swift.UInt { Swift.UInt(back - front) }

    /// As Rust's: from the bytes left, of which a character is at least one and at most four.
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        ((remaining + 3) / 4, remaining)
    }

    /// `Chars` derives `Clone`: what it has left of the text it borrows.
    public enum Clone: CloneWitness {
        public typealias Value = Chars

        public static func clone(_ value: Chars, at location: Location) throws(Panic) -> Chars {
            Chars(as: value).dropsAs(value)
        }
    }
}

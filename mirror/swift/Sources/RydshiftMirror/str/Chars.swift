/// `str::chars`: the characters of UTF-8 text, from either end.
public final class Chars: Iter<Unicode.Scalar> {
    let bytes: ArraySlice<UInt8>
    var front: Swift.Int
    var back: Swift.Int

    public init(_ text: Str) {
        bytes = text.bytes
        front = text.bytes.startIndex
        back = text.bytes.endIndex
    }

    /// The character whose UTF-8 is the `width` bytes from `start`.
    private func scalar(_ start: Swift.Int, _ width: Swift.Int) -> Unicode.Scalar {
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

    override public func next() throws(Panic) -> Unicode.Scalar? {
        guard front < back else { return nil }
        let lead = bytes[front]
        let width = lead < 0x80 ? 1 : lead < 0xE0 ? 2 : lead < 0xF0 ? 3 : 4
        defer { front += width }
        return scalar(front, width)
    }

    override public func nextBack() throws(Panic) -> Unicode.Scalar? {
        guard front < back else { return nil }
        var start = back - 1
        while bytes[start] & 0xC0 == 0x80 { start -= 1 }
        let width = back - start
        back = start
        return scalar(start, width)
    }

    /// As Rust's: from the bytes left, of which a character is at least one and at most four.
    override public func sizeHint() throws(Panic) -> SizeHint {
        let left = Swift.UInt(back - front)
        return ((left + 3) / 4, left)
    }
}

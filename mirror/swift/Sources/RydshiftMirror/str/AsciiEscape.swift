/// `ascii::EscapeDefault`, of `ascii::escape_default` and `u8::escape_ascii`: the bytes that escape
/// one byte, stepped from either end, which writes what it has left as its `Display`.
public final class AsciiEscape: Iter<UInt8> {
    let written: ArraySlice<UInt8>
    var front: Swift.Int
    var back: Swift.Int

    init(_ written: ArraySlice<UInt8>, front: Swift.Int, back: Swift.Int) {
        self.written = written
        self.front = front
        self.back = back
    }

    /// `ascii::escape_default` and `u8::escape_ascii`.
    public static func escapeDefault(_ byte: UInt8) -> AsciiEscape {
        let written = EscapeAscii.escaped(byte)
        return AsciiEscape(written, front: written.startIndex, back: written.endIndex)
    }

    var left: Swift.UInt { Swift.UInt(back - front) }

    override func nextImpl() throws(Panic) -> UInt8? {
        guard front < back else { return nil }
        defer { front += 1 }
        return written[front]
    }

    override func nextBackImpl() throws(Panic) -> UInt8? {
        guard front < back else { return nil }
        back -= 1
        return written[back]
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (left, left) }
    override func lenImpl() throws(Panic) -> Swift.UInt { left }

    public enum Clone: CloneWitness {
        public typealias Value = AsciiEscape

        public static func clone(_ value: AsciiEscape, at location: Location) throws(Panic) -> AsciiEscape {
            AsciiEscape(value.written, front: value.front, back: value.back)
        }
    }

    /// What it has left, unpadded.
    public enum Display: DisplayWitness {
        public typealias Value = AsciiEscape

        public static func fmt(_ value: AsciiEscape, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str(bytes: value.written[value.front..<value.back]))
        }
    }

    /// `EscapeDefault { .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = AsciiEscape

        public static func fmt(_ value: AsciiEscape, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("EscapeDefault")).finishNonExhaustive()
        }
    }
}

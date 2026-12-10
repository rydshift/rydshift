/// `<[u8]>::utf8_chunks`: the bytes as runs of valid UTF-8, each followed by the invalid bytes that
/// end it, as Rust's `Utf8Chunks` finds them; and `<[u8]>::escape_ascii`, each byte as
/// `ascii::escape_default` writes it.

/// `Utf8Chunk`: a run of valid UTF-8, and the invalid bytes after it.
public struct Utf8Chunk: Equatable {
    let validText: Str
    let invalidBytes: ArraySlice<UInt8>

    public func valid() -> Str { validText }
    public func invalid() -> ArraySlice<UInt8> { invalidBytes }

    public static func == (left: Utf8Chunk, right: Utf8Chunk) -> Swift.Bool {
        left.validText == right.validText && left.invalidBytes.elementsEqual(right.invalidBytes)
    }

    /// `#[derive(Debug)]`: `Utf8Chunk { valid, invalid }`.
    public enum Debug: DebugWitness {
        public typealias Value = Utf8Chunk

        public static func fmt(_ value: Utf8Chunk, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Utf8Chunk"),
                [
                    (Str("valid"), debugValue(value.validText, Str.Debug.self)),
                    (Str("invalid"), debugValue(value.invalidBytes, Slices<UInt8>.Debug<Integer<UInt8>.Debug>.self)),
                ])
        }
    }

    public typealias Clone = Copied<Utf8Chunk>
    public typealias PartialEq = Primitive<Utf8Chunk>
}

/// `utf8_char_width`.
func utf8Width(_ byte: UInt8) -> Swift.Int {
    switch byte {
    case 0x00...0x7F: 1
    case 0xC2...0xDF: 2
    case 0xE0...0xEF: 3
    case 0xF0...0xF4: 4
    default: 0
    }
}

/// `Utf8Chunks`: the chunks of what it has left of the bytes.
public final class Utf8Chunks: Iter<Utf8Chunk> {
    var source: ArraySlice<UInt8>

    init(_ source: ArraySlice<UInt8>) {
        self.source = source
    }

    override func nextImpl() throws(Panic) -> Utf8Chunk? {
        guard !source.isEmpty else { return nil }
        let base = source.startIndex
        let at = { (offset: Swift.Int) -> UInt8 in base + offset < self.source.endIndex ? self.source[base + offset] : 0 }
        let continues = { (byte: UInt8) in byte & 0xC0 == 0x80 }
        var index = 0
        var validUpTo = 0
        scan: while base + index < source.endIndex {
            let byte = at(index)
            index += 1
            if byte >= 0x80 {
                switch utf8Width(byte) {
                case 2:
                    guard continues(at(index)) else { break scan }
                    index += 1
                case 3:
                    let second = at(index)
                    switch (byte, second) {
                    case (0xE0, 0xA0...0xBF), (0xE1...0xEC, 0x80...0xBF), (0xED, 0x80...0x9F), (0xEE...0xEF, 0x80...0xBF): break
                    default: break scan
                    }
                    index += 1
                    guard continues(at(index)) else { break scan }
                    index += 1
                case 4:
                    let second = at(index)
                    switch (byte, second) {
                    case (0xF0, 0x90...0xBF), (0xF1...0xF3, 0x80...0xBF), (0xF4, 0x80...0x8F): break
                    default: break scan
                    }
                    index += 1
                    guard continues(at(index)) else { break scan }
                    index += 1
                    guard continues(at(index)) else { break scan }
                    index += 1
                default:
                    break scan
                }
            }
            validUpTo = index
        }
        let inspected = source[base..<(base + index)]
        source = source[(base + index)...]
        return Utf8Chunk(
            validText: Str(bytes: inspected.prefix(validUpTo)), invalidBytes: inspected.dropFirst(validUpTo))
    }

    public enum Clone: CloneWitness {
        public typealias Value = Utf8Chunks

        public static func clone(_ value: Utf8Chunks, at location: Location) throws(Panic) -> Utf8Chunks {
            Utf8Chunks(value.source)
        }
    }

    /// `Utf8Chunks { source: ".." }`: what it has left, as text where it is valid, each `char`
    /// escaped as text's `Debug` escapes it, and each invalid byte as `\xHH`.
    public enum Debug: DebugWitness {
        public typealias Value = Utf8Chunks

        public static func fmt(_ value: Utf8Chunks, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let source = value.source
            return try Formatter.debugStruct(
                formatter, Str("Utf8Chunks"),
                [
                    (Str("source"), DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
                        var text: [UInt8] = [0x22]
                        let chunks = Utf8Chunks(source)
                        while let chunk = try chunks.next() {
                            for character in Swift.String(decoding: chunk.validText.bytes, as: UTF8.self).unicodeScalars {
                                text += Char.escapedDebug(character, quote: "\"")
                            }
                            for byte in chunk.invalidBytes {
                                let hex = Swift.String(byte, radix: 16, uppercase: true)
                                text += Swift.Array("\\x\(hex.count == 1 ? "0" + hex : hex)".utf8)
                            }
                        }
                        text.append(0x22)
                        return try written.writeStr(Str(bytes: text[...]))
                    })
                ])
        }
    }
}

/// `EscapeAscii`: each byte as `ascii::escape_default` writes it, stepped from either end as
/// Rust's `FlatMap` of the escapes steps them.
public final class EscapeAscii: Iter<UInt8> {
    var bytes: ArraySlice<UInt8>
    var front: ArraySlice<UInt8>?
    var back: ArraySlice<UInt8>?

    init(_ bytes: ArraySlice<UInt8>, front: ArraySlice<UInt8>? = nil, back: ArraySlice<UInt8>? = nil) {
        self.bytes = bytes
        self.front = front
        self.back = back
    }

    /// What `ascii::escape_default` writes of `byte`.
    static func escaped(_ byte: UInt8) -> ArraySlice<UInt8> {
        switch byte {
        case 0x09: return Swift.Array("\\t".utf8)[...]
        case 0x0D: return Swift.Array("\\r".utf8)[...]
        case 0x0A: return Swift.Array("\\n".utf8)[...]
        case 0x5C, 0x27, 0x22: return [0x5C, byte]
        case 0x20...0x7E: return [byte]
        default:
            let hex = Swift.String(byte, radix: 16)
            return Swift.Array("\\x\(hex.count == 1 ? "0" + hex : hex)".utf8)[...]
        }
    }

    override func nextImpl() throws(Panic) -> UInt8? {
        while true {
            if let escape = front {
                if let byte = escape.first {
                    front = escape.dropFirst()
                    return byte
                }
                front = nil
            }
            guard let byte = bytes.first else {
                guard let escape = back, let last = escape.first else {
                    back = nil
                    return nil
                }
                back = escape.dropFirst()
                return last
            }
            bytes = bytes.dropFirst()
            front = EscapeAscii.escaped(byte)
        }
    }

    override func nextBackImpl() throws(Panic) -> UInt8? {
        while true {
            if let escape = back {
                if let byte = escape.last {
                    back = escape.dropLast()
                    return byte
                }
                back = nil
            }
            guard let byte = bytes.last else {
                guard let escape = front, let last = escape.last else {
                    front = nil
                    return nil
                }
                front = escape.dropLast()
                return last
            }
            bytes = bytes.dropLast()
            back = EscapeAscii.escaped(byte)
        }
    }

    /// Rust's flattening: what the escapes part way through have left, and no upper bound while a
    /// byte is left.
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let started = Swift.UInt((front?.count ?? 0) + (back?.count ?? 0))
        return (started, bytes.isEmpty ? started : nil)
    }

    public enum Clone: CloneWitness {
        public typealias Value = EscapeAscii

        public static func clone(_ value: EscapeAscii, at location: Location) throws(Panic) -> EscapeAscii {
            EscapeAscii(value.bytes, front: value.front, back: value.back)
        }
    }

    /// What a clone has left, as text.
    public enum Display: DisplayWitness {
        public typealias Value = EscapeAscii

        public static func fmt(_ value: EscapeAscii, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let left = EscapeAscii(value.bytes, front: value.front, back: value.back)
            var text: [UInt8] = []
            while let byte = try left.next() { text.append(byte) }
            return try formatter.writeStr(Str(bytes: text[...]))
        }
    }

    /// `EscapeAscii { .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = EscapeAscii

        public static func fmt(_ value: EscapeAscii, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("EscapeAscii")).finishNonExhaustive()
        }
    }
}

extension Slices where Held == UInt8 {
    public static func utf8Chunks(_ bytes: ArraySlice<UInt8>) -> Utf8Chunks { Utf8Chunks(bytes) }
    public static func escapeAscii(_ bytes: ArraySlice<UInt8>) -> EscapeAscii { EscapeAscii(bytes) }
}

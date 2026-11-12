extension Str {
    /// `str::escape_debug`: each character's `char::escape_debug` in turn, which escapes both
    /// quotes.
    public func escapeDebug() -> StrEscapeDebug {
        StrEscapeDebug(self)
    }

    /// `char::escape_debug` of `character`, as the characters it writes.
    static func escapedDebug(_ character: Unicode.Scalar) -> [Unicode.Scalar] {
        let bytes: [UInt8] = character == "\"" ? [0x5C, 0x22] : Char.escapedDebug(character, quote: "'")
        return Swift.Array(Swift.String(decoding: bytes, as: UTF8.self).unicodeScalars)
    }
}

extension Char {
    /// `char::escape_debug`: the characters it writes, both quotes escaped.
    public static func escapeDebug(_ character: Unicode.Scalar) -> CharEscapeDebug {
        CharEscapeDebug(character)
    }
}

/// `char::EscapeDebug`: what a `char`'s escape writes, the `char` alone where it writes as it is,
/// and how far it has been stepped.
public final class CharEscapeDebug: Iter<Unicode.Scalar> {
    var written: [Unicode.Scalar]
    var front: Swift.Int

    init(_ character: Unicode.Scalar) {
        written = Str.escapedDebug(character)
        front = 0
    }

    /// A clone's: what `original` writes and has left.
    init(as original: CharEscapeDebug) {
        written = original.written
        front = original.front
    }

    /// Whether it writes its `char` as it is: an escape is a backslash and at least one more.
    var literal: Swift.Bool { written.count == 1 }

    override func nextImpl() throws(Panic) -> Unicode.Scalar? {
        guard front < written.count else { return nil }
        defer { front += 1 }
        return written[front]
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let left = Swift.UInt(written.count - front)
        return (left, left)
    }

    /// `EscapeDebug` derives `Clone`.
    public enum Clone: CloneWitness {
        public typealias Value = CharEscapeDebug

        public static func clone(_ value: CharEscapeDebug, at location: Location) throws(Panic)
            -> CharEscapeDebug
        {
            CharEscapeDebug(as: value)
        }
    }

    /// Rust's: a `char` written as it is is written whole however far it was stepped, as Rust
    /// reads it from where it keeps it, and an escape writes what it has left, unpadded.
    public enum Display: DisplayWitness {
        public typealias Value = CharEscapeDebug

        public static func fmt(_ value: CharEscapeDebug, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            if value.literal, let character = value.written.first {
                return try formatter.writeChar(character)
            }
            let left = value.written[value.front...].flatMap { (character: Unicode.Scalar) in
                Swift.Array(Swift.String(character).utf8)
            }
            return try formatter.writeStr(Str(bytes: left[...]))
        }
    }
}

/// `str::EscapeDebug`: Rust's `flat_map` of the characters it has left into their escapes.
public final class StrEscapeDebug: Iter<Unicode.Scalar> {
    var chars: Chars
    var front: CharEscapeDebug?
    /// Whether its characters ran out, which lets go of them, as Rust's `Fuse` does.
    var fusedOut = false

    init(_ text: Str) {
        chars = Chars(text)
    }

    /// A clone's: the characters `original` has left and the escape it is part way through.
    init(as original: StrEscapeDebug) {
        chars = Chars(as: original.chars)
        front = original.front.map { (escape: CharEscapeDebug) in CharEscapeDebug(as: escape) }
        fusedOut = original.fusedOut
    }

    override func nextImpl() throws(Panic) -> Unicode.Scalar? {
        while true {
            if let escape = front {
                if let character = try escape.next() { return character }
                front = nil
            }
            if fusedOut { return nil }
            guard let character = try chars.next() else {
                fusedOut = true
                return nil
            }
            front = CharEscapeDebug(character)
        }
    }

    /// `EscapeDebug { inner: FlatMap { inner: FlattenCompat { iter: Fuse { iter }, frontiter,
    /// backiter } } }`, of the characters it has left and the escape part way through.
    public enum Debug: DebugWitness {
        public typealias Value = StrEscapeDebug

        public static func fmt(_ value: StrEscapeDebug, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let front = debugValue(value.front, Option<CharEscapeDebug>.Debug<CharEscapeDebug.Debug>.self)
            return try debugTextEscape("EscapeDebug", formatter, value.chars, value.fusedOut, front)
        }
    }

    /// Rust's flattening: what the escape part way through has left, and no upper bound while a
    /// character is left.
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let started = try front?.sizeHint().0 ?? 0
        return (started, chars.remaining == 0 ? started : nil)
    }

    /// `EscapeDebug` derives `Clone`.
    public enum Clone: CloneWitness {
        public typealias Value = StrEscapeDebug

        public static func clone(_ value: StrEscapeDebug, at location: Location) throws(Panic)
            -> StrEscapeDebug
        {
            StrEscapeDebug(as: value)
        }
    }

    /// Rust's: each character a clone has left, by `write_char`, unpadded.
    public enum Display: DisplayWitness {
        public typealias Value = StrEscapeDebug

        public static func fmt(_ value: StrEscapeDebug, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            let left = StrEscapeDebug(as: value)
            while let character = try left.next() {
                if case .err(let error) = try formatter.writeChar(character) { return .err(error) }
            }
            return .ok(())
        }
    }
}

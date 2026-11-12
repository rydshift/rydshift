/// `char::escape_default` and `char::escape_unicode`, and text's escapes made of each `char`'s:
/// what each writes, its `Display` of what it has left, and its `Debug`, as Rust's.

/// Which of a `char`'s escapes, which its `Debug` names.
public enum EscapeKind {
    case defaultEscape
    case unicode

    var name: StaticString {
        switch self {
        case .defaultEscape: "EscapeDefault"
        case .unicode: "EscapeUnicode"
        }
    }

    /// What the escape of `character` writes.
    func written(_ character: Unicode.Scalar) -> [Unicode.Scalar] {
        let unicode = Swift.Array("\\u{\(Swift.String(character.value, radix: 16))}".unicodeScalars)
        switch self {
        case .unicode:
            return unicode
        case .defaultEscape:
            switch character {
            case "\t": return ["\\", "t"]
            case "\r": return ["\\", "r"]
            case "\n": return ["\\", "n"]
            case "\\", "'", "\"": return ["\\", character]
            default: return (0x20...0x7E).contains(character.value) ? [character] : unicode
            }
        }
    }
}

/// `char::EscapeDefault` and `char::EscapeUnicode`: what the escape writes, and how far it has
/// been stepped.
public final class CharEscape: Iter<Unicode.Scalar> {
    let written: [Unicode.Scalar]
    var front: Swift.Int
    let kind: EscapeKind

    init(_ character: Unicode.Scalar, _ kind: EscapeKind) {
        written = kind.written(character)
        front = 0
        self.kind = kind
    }

    /// A clone's: what `original` writes and has left.
    init(as original: CharEscape) {
        written = original.written
        front = original.front
        kind = original.kind
    }

    var left: ArraySlice<Unicode.Scalar> { written[front...] }

    override func nextImpl() throws(Panic) -> Unicode.Scalar? {
        guard front < written.count else { return nil }
        defer { front += 1 }
        return written[front]
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let count = Swift.UInt(written.count - front)
        return (count, count)
    }

    func text() -> Str {
        Str(bytes: left.flatMap { (character: Unicode.Scalar) in Swift.Array(Swift.String(character).utf8) }[...])
    }

    public enum Clone: CloneWitness {
        public typealias Value = CharEscape

        public static func clone(_ value: CharEscape, at location: Location) throws(Panic) -> CharEscape {
            CharEscape(as: value)
        }
    }

    /// What it has left, unpadded.
    public enum Display: DisplayWitness {
        public typealias Value = CharEscape

        public static func fmt(_ value: CharEscape, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(value.text())
        }
    }

    /// `EscapeDefault(EscapeIterInner('..'))`, or `EscapeUnicode`: what it has left, quoted.
    public enum Debug: DebugWitness {
        public typealias Value = CharEscape

        public static func fmt(_ value: CharEscape, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let text = value.text()
            return try debugWrapped(value.kind.name, formatter) { (inner: Formatter) throws(Panic) -> FmtResult in
                try debugWrapped("EscapeIterInner", inner) { (quoted: Formatter) throws(Panic) -> FmtResult in
                    guard case .ok = try quoted.writeStr(Str("'")) else { return .err(FmtError()) }
                    guard case .ok = try quoted.writeStr(text) else { return .err(FmtError()) }
                    return try quoted.writeStr(Str("'"))
                }
            }
        }
    }
}

extension Char {
    public static func escapeDefault(_ character: Unicode.Scalar) -> CharEscape {
        CharEscape(character, .defaultEscape)
    }

    public static func escapeUnicode(_ character: Unicode.Scalar) -> CharEscape {
        CharEscape(character, .unicode)
    }
}

/// `name { inner: FlatMap { inner: FlattenCompat { iter: Fuse { iter }, frontiter, backiter } } }`:
/// the characters an escape of text has left, unless they ran out, and `front`, the escape it is
/// part way through.
func debugTextEscape(
    _ name: StaticString, _ formatter: Formatter, _ chars: Chars, _ fusedOut: Swift.Bool, _ front: DynDebug
) throws(Panic) -> FmtResult {
    let fuse = DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
        try Formatter.debugStruct(
            written, Str("Fuse"),
            [
                (Str("iter"), DynDebug { (held: Formatter) throws(Panic) -> FmtResult in
                    if fusedOut { return try held.writeStr(Str("None")) }
                    return try debugWrapped("Some", held) { (shown: Formatter) throws(Panic) -> FmtResult in
                        try debugAdapter("Map", chars, Chars.Debug.self, shown)
                    }
                })
            ])
    }
    let compat = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
        try Formatter.debugStruct(
            inner, Str("FlattenCompat"),
            [
                (Str("iter"), fuse),
                (Str("frontiter"), front),
                (Str("backiter"), DynDebug { (held: Formatter) throws(Panic) -> FmtResult in try held.writeStr(Str("None")) }),
            ])
    }
    let flatMap = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
        try Formatter.debugStruct(inner, Str("FlatMap"), [(Str("inner"), compat)])
    }
    return try Formatter.debugStruct(formatter, Str(name), [(Str("inner"), flatMap)])
}

/// `str::EscapeDefault` and `str::EscapeUnicode`: each character's escape in turn, as Rust's
/// `FlatMap` of them steps them.
public final class StrEscape: Iter<Unicode.Scalar> {
    var chars: Chars
    var front: CharEscape?
    /// Whether its characters ran out, which lets go of them, as Rust's `Fuse` does.
    var fusedOut = false
    let kind: EscapeKind

    init(_ text: Str, _ kind: EscapeKind) {
        chars = Chars(text)
        self.kind = kind
    }

    /// A clone's: the characters `original` has left and the escape it is part way through.
    init(as original: StrEscape) {
        chars = Chars(as: original.chars)
        front = original.front.map { (escape: CharEscape) in CharEscape(as: escape) }
        fusedOut = original.fusedOut
        kind = original.kind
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
            front = CharEscape(character, kind)
        }
    }

    /// Rust's flattening: what the escape part way through has left, and no upper bound while a
    /// character is left.
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let started = try front?.sizeHint().0 ?? 0
        return (started, chars.remaining == 0 ? started : nil)
    }

    public enum Clone: CloneWitness {
        public typealias Value = StrEscape

        public static func clone(_ value: StrEscape, at location: Location) throws(Panic) -> StrEscape {
            StrEscape(as: value)
        }
    }

    /// Each character a clone has left, unpadded.
    public enum Display: DisplayWitness {
        public typealias Value = StrEscape

        public static func fmt(_ value: StrEscape, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let left = StrEscape(as: value)
            while let character = try left.next() {
                if case .err(let error) = try formatter.writeChar(character) { return .err(error) }
            }
            return .ok(())
        }
    }

    /// `EscapeDefault { inner: FlatMap { .. } }`, or `EscapeUnicode`.
    public enum Debug: DebugWitness {
        public typealias Value = StrEscape

        public static func fmt(_ value: StrEscape, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let front = debugValue(value.front, Option<CharEscape>.Debug<CharEscape.Debug>.self)
            return try debugTextEscape(value.kind.name, formatter, value.chars, value.fusedOut, front)
        }
    }
}

extension Str {
    public func escapeDefault() -> StrEscape { StrEscape(self, .defaultEscape) }
    public func escapeUnicode() -> StrEscape { StrEscape(self, .unicode) }
}

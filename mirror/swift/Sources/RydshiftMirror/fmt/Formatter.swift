/// `fmt::Error`, a struct of no fields, whose derives are a unit's: every one equal to every
/// other, and nothing hashed.
public struct FmtError: Comparable, Sendable {
    public init() {}

    public static func < (lhs: FmtError, rhs: FmtError) -> Swift.Bool { false }

    public enum Debug: DebugWitness {
        public typealias Value = FmtError

        public static func fmt(_ value: FmtError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("Error"))
        }
    }

    /// Rust's writes its message as a `str`'s `Display` writes it, padded.
    public enum Display: DisplayWitness {
        public typealias Value = FmtError

        public static func fmt(_ value: FmtError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Array("an error occurred when formatting an argument".utf8))
        }
    }

    public enum Hash: HashWitness {
        public typealias Value = FmtError

        public static func hash<State, Hashing: HasherWitness>(
            _ value: FmtError, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {}
    }

    public enum Default: DefaultWitness {
        public typealias Value = FmtError
        public static func `default`() throws(Panic) -> FmtError { FmtError() }
    }

    public typealias Clone = Copied<FmtError>
    public typealias Copy = Copied<FmtError>
    public typealias PartialEq = Primitive<FmtError>
    public typealias PartialOrd = Ordered<FmtError>
    public typealias Ord = Ordered<FmtError>
}

/// `fmt::Result`.
public typealias FmtResult = RustResult<(), FmtError>

/// `fmt::Alignment`.
public enum Alignment {
    case left
    case right
    case center
}

/// How `{:x?}` and `{:X?}` write integers in `Debug`.
public enum DebugHex {
    case lower
    case upper
}

/// Where a formatter's text goes.
public protocol FormatSink: AnyObject {
    func writeStr(_ text: Str) throws(Panic) -> FmtResult
    func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult
}

/// The witness of a crate's `fmt::Write` impl. Its defaults are Rust's defaults.
public protocol FmtWriteWitness {
    associatedtype Value
    static func writeStr(_ writer: MutRef<Value>, _ text: Str) throws(Panic) -> FmtResult
    static func writeChar(_ writer: MutRef<Value>, _ character: Unicode.Scalar) throws(Panic) -> FmtResult
    static func writeFmt(_ writer: MutRef<Value>, _ arguments: Arguments) throws(Panic) -> FmtResult
}

extension FmtWriteWitness {
    public static func writeChar(
        _ writer: MutRef<Value>, _ character: Unicode.Scalar
    ) throws(Panic) -> FmtResult {
        try writeStr(writer, Str(bytes: Char.utf8(character)[...]))
    }

    public static func writeFmt(
        _ writer: MutRef<Value>, _ arguments: Arguments
    ) throws(Panic) -> FmtResult {
        if let text = arguments.asStr() { return try writeStr(writer, text) }
        return try arguments.write(to: WitnessFormatSink(writer, Self.self))
    }
}

extension Formatter {
    /// `impl fmt::Write for Formatter`, named as a witness when generic formatting uses it.
    public enum FmtWrite: FmtWriteWitness {
        public typealias Value = Formatter

        public static func writeStr(_ writer: MutRef<Formatter>, _ text: Str) throws(Panic) -> FmtResult {
            try writer.value.writeStr(text)
        }

        public static func writeChar(
            _ writer: MutRef<Formatter>, _ character: Unicode.Scalar
        ) throws(Panic) -> FmtResult {
            try writer.value.writeChar(character)
        }

        public static func writeFmt(
            _ writer: MutRef<Formatter>, _ arguments: Arguments
        ) throws(Panic) -> FmtResult {
            try writer.value.writeFmt(arguments)
        }
    }
}

final class WitnessFormatSink<Writing: FmtWriteWitness>: FormatSink {
    let writer: MutRef<Writing.Value>

    init(_ writer: MutRef<Writing.Value>, _ writing: Writing.Type) {
        self.writer = writer
    }

    func writeStr(_ text: Str) throws(Panic) -> FmtResult {
        try Writing.writeStr(writer, text)
    }

    func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        try Writing.writeChar(writer, character)
    }
}

/// A sink that keeps what it is written, as a `String` written to by `format!` does.
public final class ByteSink: FormatSink {
    public var bytes: [UInt8] = []

    public init() {}

    public func writeStr(_ text: Str) throws(Panic) -> FmtResult {
        self.bytes.append(contentsOf: text.bytes)
        return .ok(())
    }

    public func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        self.bytes.append(contentsOf: Char.utf8(character))
        return .ok(())
    }

    func write(_ bytes: ArraySlice<UInt8>) {
        self.bytes.append(contentsOf: bytes)
    }
}

/// `fmt::Formatter`: a sink, and the options of the placeholder being written.
public final class Formatter {
    var sink: FormatSink
    public var fill: Unicode.Scalar = " "
    public var align: Alignment?
    public var signPlus = false
    public var signMinus = false
    public var alternate = false
    public var zeroPad = false
    public var debugHex: DebugHex?
    public var width: Int?
    public var precision: Int?

    public init(_ sink: FormatSink) {
        self.sink = sink
    }

    public func replace(with other: Formatter) -> Formatter {
        swap(with: other)
        return other
    }

    public func swap(with other: Formatter) {
        if self === other { return }
        Swift.swap(&sink, &other.sink)
        Swift.swap(&fill, &other.fill)
        Swift.swap(&align, &other.align)
        Swift.swap(&signPlus, &other.signPlus)
        Swift.swap(&signMinus, &other.signMinus)
        Swift.swap(&alternate, &other.alternate)
        Swift.swap(&zeroPad, &other.zeroPad)
        Swift.swap(&debugHex, &other.debugHex)
        Swift.swap(&width, &other.width)
        Swift.swap(&precision, &other.precision)
    }

    /// `Formatter::write_str`.
    public func writeStr(_ text: Str) throws(Panic) -> FmtResult {
        try written(text.bytes)
    }

    /// `Formatter::debug_c_like_enum_write_str`, which a derived `Debug` of a fieldless enum
    /// calls: the name in `names`, separated by spaces, that starts at the byte `start`, written as
    /// `write_str(&names[start..].split(' ').next().unwrap())`.
    public func debugCLikeEnumWriteStr(_ names: Str, _ start: Swift.UInt) throws(Panic) -> FmtResult {
        guard let rest = names.getFrom(start) else {
            fatalError("rydshift: a derived enum name began outside its compiler-written text")
        }
        return try written(rest.bytes.prefix { value in value != UInt8(ascii: " ") })
    }

    func written(_ bytes: ArraySlice<UInt8>) throws(Panic) -> FmtResult {
        try sink.writeStr(Str(bytes: bytes))
    }

    func written(_ bytes: [UInt8]) throws(Panic) -> FmtResult {
        try written(bytes[...])
    }

    /// Writes `count` fills.
    func fills(_ count: Int) throws(Panic) -> FmtResult {
        for _ in 0..<max(count, 0) {
            if case .err(let error) = try sink.writeChar(fill) { return .err(error) }
        }
        return .ok(())
    }

    /// The fills before a value `padding` short of the width, as the alignment, or `default`,
    /// asks: Rust's `Formatter::padding`. Gives how many to write after it.
    func padding(_ padding: Int, _ default: Alignment) throws(Panic) -> RustResult<Int, FmtError> {
        let (before, after): (Int, Int)
        switch align ?? `default` {
        case .left: (before, after) = (0, padding)
        case .right: (before, after) = (padding, 0)
        case .center: (before, after) = (padding / 2, (padding + 1) / 2)
        }
        if case .err(let error) = try fills(before) { return .err(error) }
        return .ok(after)
    }

    /// `Formatter::pad`: `text`, cut to the precision in characters and padded to the width.
    public func pad(_ text: [UInt8]) throws(Panic) -> FmtResult {
        if width == nil && precision == nil { return try written(text) }
        var shown = text[...]
        if let precision {
            shown = Utf8.prefix(text, characters: precision)
        }
        guard let width else { return try written(shown) }
        let characters = Utf8.characters(shown)
        if characters >= width { return try written(shown) }
        let after: Int
        switch try padding(width - characters, .left) {
        case .ok(let count): after = count
        case .err(let error): return .err(error)
        }
        if case .err(let error) = try written(shown) { return .err(error) }
        return try fills(after)
    }

    /// `Formatter::pad_integral`: the digits of an integer, with its sign and, for `#`, its
    /// prefix, padded to the width.
    public func padIntegral(_ nonNegative: Bool, _ prefix: [UInt8], _ digits: [UInt8]) throws(Panic)
        -> FmtResult
    {
        var length = digits.count
        var sign: Unicode.Scalar?
        if !nonNegative {
            sign = "-"
            length += 1
        } else if signPlus {
            sign = "+"
            length += 1
        }
        let shownPrefix = alternate ? prefix : []
        length += Utf8.characters(shownPrefix[...])
        func head() throws(Panic) -> FmtResult {
            if let sign, case .err(let error) = try sink.writeChar(sign) { return .err(error) }
            return shownPrefix.isEmpty ? .ok(()) : try written(shownPrefix)
        }
        guard let width, length < width else {
            if case .err(let error) = try head() { return .err(error) }
            return try written(digits)
        }
        if zeroPad {
            // Restored once the digits are written, and not when writing fails: Rust's `?`
            // returns before it restores them.
            let (savedFill, savedAlign) = (fill, align)
            (fill, align) = ("0", .right)
            if case .err(let error) = try head() { return .err(error) }
            let after: Int
            switch try padding(width - length, .right) {
            case .ok(let count): after = count
            case .err(let error): return .err(error)
            }
            if case .err(let error) = try written(digits) { return .err(error) }
            if case .err(let error) = try fills(after) { return .err(error) }
            (fill, align) = (savedFill, savedAlign)
            return .ok(())
        }
        let after: Int
        switch try padding(width - length, .right) {
        case .ok(let count): after = count
        case .err(let error): return .err(error)
        }
        if case .err(let error) = try head() { return .err(error) }
        if case .err(let error) = try written(digits) { return .err(error) }
        return try fills(after)
    }

    /// `Formatter::write_fmt`: what `arguments` write, each argument with its own options.
    public func writeFmt(_ arguments: Arguments) throws(Panic) -> FmtResult {
        try arguments.write(to: sink)
    }
}

/// Counting and cutting UTF-8 by characters, as Rust's padding counts `chars`.
enum Utf8 {
    /// How many characters `bytes` hold: every byte that does not continue one starts one.
    static func characters(_ bytes: ArraySlice<UInt8>) -> Int {
        bytes.reduce(0) { count, byte in byte & 0xC0 == 0x80 ? count : count + 1 }
    }

    /// The first `characters` characters of `bytes`.
    static func prefix(_ bytes: [UInt8], characters: Int) -> ArraySlice<UInt8> {
        var seen = 0
        for (index, byte) in bytes.enumerated() where byte & 0xC0 != 0x80 {
            if seen == characters { return bytes[..<index] }
            seen += 1
        }
        return bytes[...]
    }
}

extension Formatter {
    /// `Formatter::write_char`.
    public func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        try sink.writeChar(character)
    }
}

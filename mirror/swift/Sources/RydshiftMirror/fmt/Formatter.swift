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
    /// Writes `bytes`, which are UTF-8; false when the sink fails, as `fmt::Error`.
    func write(_ bytes: ArraySlice<UInt8>) throws(Panic) -> Bool
}

/// A sink that keeps what it is written, as a `String` written to by `format!` does.
public final class ByteSink: FormatSink {
    public var bytes: [UInt8] = []

    public init() {}

    public func write(_ bytes: ArraySlice<UInt8>) throws(Panic) -> Bool {
        self.bytes.append(contentsOf: bytes)
        return true
    }
}

/// `fmt::Formatter`: a sink, and the options of the placeholder being written.
public final class Formatter {
    let sink: FormatSink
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
        return try written(rest.bytes.prefix { $0 != UInt8(ascii: " ") })
    }

    func written(_ bytes: ArraySlice<UInt8>) throws(Panic) -> FmtResult {
        try sink.write(bytes) ? .ok(()) : .err(FmtError())
    }

    func written(_ bytes: [UInt8]) throws(Panic) -> FmtResult {
        try written(bytes[...])
    }

    /// Writes `count` fills.
    func fills(_ count: Int) throws(Panic) -> FmtResult {
        let fill = Array(Swift.String(Character(fill)).utf8)
        for _ in 0..<max(count, 0) {
            if case .err(let error) = try written(fill) { return .err(error) }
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
        var sign: [UInt8] = []
        if !nonNegative {
            sign = [0x2D]
            length += 1
        } else if signPlus {
            sign = [0x2B]
            length += 1
        }
        let shownPrefix = alternate ? prefix : []
        length += Utf8.characters(shownPrefix[...])
        func head() throws(Panic) -> FmtResult {
            try written(sign + shownPrefix)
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
        try written(Char.utf8(character))
    }
}

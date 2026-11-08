/// A width or precision of a placeholder: written in it, or taken from an argument.
public enum Count {
    case literal(Int)
    case argument(Int)
}

/// One `{...}` of a template, with what it asks of the argument it writes.
public struct Placeholder {
    public let argument: Int
    public let fill: Unicode.Scalar
    public let align: Alignment?
    public let signPlus: Bool
    public let signMinus: Bool
    public let alternate: Bool
    public let zeroPad: Bool
    public let debugHex: DebugHex?
    public let width: Count?
    public let precision: Count?

    public init(
        argument: Int, fill: Unicode.Scalar, align: Alignment?, signPlus: Bool, signMinus: Bool,
        alternate: Bool, zeroPad: Bool, debugHex: DebugHex?, width: Count?, precision: Count?
    ) {
        self.argument = argument
        self.fill = fill
        self.align = align
        self.signPlus = signPlus
        self.signMinus = signMinus
        self.alternate = alternate
        self.zeroPad = zeroPad
        self.debugHex = debugHex
        self.width = width
        self.precision = precision
    }
}

/// A part of a `format_args!` template: text written as it is, or a placeholder.
public enum Piece {
    case literal(StaticString)
    /// Text the program made, as `Arguments::from_str` is given.
    case text(Str)
    case placeholder(Placeholder)
}

/// `fmt::rt::Argument`: a value with how it writes itself, or a count a placeholder reads.
public struct Argument {
    enum Kind {
        case render((Formatter) throws(Panic) -> FmtResult)
        case count(Int)
    }

    let kind: Kind

    /// A value that `render` writes to a formatter.
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult) {
        kind = .render(render)
    }

    /// `Argument::from_usize`: a count, which a formatter holds in 16 bits, so one past them panics
    /// where the `format_args!` that hands it is.
    public init(count: Swift.UInt, at location: Location) throws(Panic) {
        guard count <= Swift.UInt(UInt16.max) else {
            try Panics.raise("Formatting argument out of range", at: location)
        }
        kind = .count(Int(count))
    }
}

/// `fmt::Arguments`: a template and the arguments its placeholders write.
public struct Arguments {
    let template: [Piece]
    let arguments: [Argument]

    public init(_ template: [Piece], _ arguments: [Argument]) {
        self.template = template
        self.arguments = arguments
    }

    /// `Arguments::from_str`: a template that is only `text`.
    public init(text: Str) {
        template = [.text(text)]
        arguments = []
    }

    /// `Arguments::estimated_capacity`: the literal pieces' length, doubled where a placeholder
    /// follows them, and nothing where one leads and they are under sixteen bytes.
    var estimatedCapacity: Swift.UInt {
        if let text = asStr() { return Swift.UInt(text.bytes.count) }
        var length: Swift.UInt = 0
        var startsWithPlaceholder = false
        for piece in template {
            switch piece {
            case .literal(let text): length &+= Swift.UInt(text.utf8CodeUnitCount)
            case .text(let text): length &+= Swift.UInt(text.bytes.count)
            case .placeholder: if length == 0 { startsWithPlaceholder = true }
            }
        }
        return startsWithPlaceholder && length < 16 ? 0 : length &* 2
    }

    /// `fmt::write`: writes each piece of the template to `sink`, each placeholder by its
    /// argument with a formatter set to what the placeholder asks.
    func write(to sink: FormatSink) throws(Panic) -> FmtResult {
        let formatter = Formatter(sink)
        for piece in template {
            switch piece {
            case .literal(let text):
                let bytes = text.withUTF8Buffer { buffer in Array(buffer) }
                if case .err(let error) = try sink.writeStr(Str(bytes: bytes[...])) { return .err(error) }
            case .text(let text):
                if case .err(let error) = try sink.writeStr(text) { return .err(error) }
            case .placeholder(let placeholder):
                formatter.fill = placeholder.fill
                formatter.align = placeholder.align
                formatter.signPlus = placeholder.signPlus
                formatter.signMinus = placeholder.signMinus
                formatter.alternate = placeholder.alternate
                formatter.zeroPad = placeholder.zeroPad
                formatter.debugHex = placeholder.debugHex
                formatter.width = try count(placeholder.width)
                formatter.precision = try count(placeholder.precision)
                guard case .render(let render) = try argument(placeholder.argument).kind else {
                    fatalError("rydshift: a format placeholder refers to a count argument")
                }
                if case .err(let error) = try render(formatter) { return .err(error) }
            }
        }
        return .ok(())
    }

    func argument(_ index: Int) throws(Panic) -> Argument {
        guard arguments.indices.contains(index) else {
            fatalError("rydshift: a format argument index is out of range")
        }
        return arguments[index]
    }

    func count(_ count: Count?) throws(Panic) -> Int? {
        switch count {
        case nil: return nil
        case .literal(let value): return value
        case .argument(let index):
            guard case .count(let value) = try argument(index).kind else {
                fatalError("rydshift: a format count argument was not created with count()")
            }
            return value
        }
    }

    /// What the arguments write, and whether an implementation failed on its own part way,
    /// which a writer that keeps all it is given never makes it do.
    func written() throws(Panic) -> (bytes: [UInt8], failed: Bool) {
        let sink = ByteSink()
        let result = try write(to: sink)
        if case .err = result { return (sink.bytes, true) }
        return (sink.bytes, false)
    }

    /// The text of the arguments, for a panic's message, which shows what they wrote whether an
    /// implementation failed or not.
    func text() throws(Panic) -> [UInt8] {
        try written().bytes
    }

    /// Whether they format nothing, which makes Rust's `Arguments::as_str` a `&'static str`.
    var literal: Bool {
        !template.contains { (piece: Piece) in
            if case .placeholder = piece { return true }
            return false
        }
    }
}

extension Arguments {
    public enum Debug: DebugWitness {
        public typealias Value = Arguments

        public static func fmt(_ value: Arguments, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeFmt(value)
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = Arguments

        public static func fmt(_ value: Arguments, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeFmt(value)
        }
    }

    public typealias Clone = Copied<Arguments>
    public typealias Copy = Copied<Arguments>
}

/// What `format!` and printing panic with when an implementation fails on its own.
let streamDidNot = "a formatting trait implementation returned an error when the underlying stream did not"

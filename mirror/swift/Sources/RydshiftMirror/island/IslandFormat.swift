/// A formatter lent to an island (`rydshift_island/src/wire/format.rs`): it crosses as how it
/// formats, the island formats with a formatter of the same options into text of its own, and
/// that text comes back to be written where this formatter writes.
extension Island {
    /// A formatter's fill as a `char`, its alignment, its sign, whether it is alternate, whether
    /// it pads with zeros, its width and its precision as options of `u16`, and how `Debug`
    /// writes integers. Each choice is a byte: 0 for none, then the choices in Rust's order.
    public static var formatter: IslandCodec<Formatter> {
        IslandCodec(
            encode: { (value: Formatter, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.char.encode(value.fill, &writer)
                writer.number(Island.alignment(value.align))
                writer.number(Island.sign(value))
                writer.bool(value.alternate)
                writer.bool(value.zeroPad)
                try IslandCodecs.option(IslandCodecs.u16).encode(try Island.counted(value.width), &writer)
                try IslandCodecs.option(IslandCodecs.u16).encode(try Island.counted(value.precision), &writer)
                writer.number(Island.debugHex(value.debugHex))
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Formatter in
                fatalError("rydshift: a formatter lent to an island does not come back from it")
            })
    }

    /// A formatter the island lends the program for a call it forwards: one of the island's
    /// options, which writes into text that goes back after the answer, for the island to write
    /// where its own formatter writes.
    public static var lentFormatter: IslandCodec<Formatter> {
        IslandCodec(
            encode: { (value: Formatter, writer: inout IslandWriter) throws(Panic) in
                guard let sink = value.sink as? ByteSink else {
                    fatalError("rydshift: a formatter the island lent writes into text of its own")
                }
                // The text crosses as a `str`: its length, then its bytes.
                try writer.length(sink.bytes.count)
                writer.raw(sink.bytes[...])
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Formatter in
                try IslandHostErrors.formatter(&reader, into: ByteSink())
            })
    }

    /// Writes what an island formatted where `formatter` writes. Inside `{:#?}` that is a padding
    /// writer, which indents each line the island wrote as Rust's does a nested value's.
    public static func formatted(_ formatter: Formatter, _ text: Str) throws(Panic) {
        // The island formatted into text of its own, which never fails, and gave its result for
        // that; a sink of the program's that refuses the text has no result left to give it.
        if case .err = try formatter.written(text.bytes) {
            fatalError("rydshift: a formatter lent to an island refused the text the island wrote")
        }
    }

    static func alignment(_ align: Alignment?) -> UInt8 {
        switch align {
        case nil: return 0
        case .left: return 1
        case .right: return 2
        case .center: return 3
        }
    }

    /// The sign a formatter writes, which Rust's holds as one of `+` and `-`.
    static func sign(_ formatter: Formatter) -> UInt8 {
        if formatter.signPlus { return 1 }
        if formatter.signMinus { return 2 }
        return 0
    }

    static func debugHex(_ hex: DebugHex?) -> UInt8 {
        switch hex {
        case nil: return 0
        case .lower: return 1
        case .upper: return 2
        }
    }

    /// A width or a precision, which Rust holds in 16 bits.
    static func counted(_ count: Swift.Int?) throws(Panic) -> UInt16? {
        guard let count else { return nil }
        guard let counted = UInt16(exactly: count) else {
            fatalError("rydshift: a width or a precision of \(count) is more than a formatter can be told")
        }
        return counted
    }
}

extension IslandCodecs {
    /// `fmt::Error`, which carries nothing: its value is all the bytes of it there are.
    public static var fmtError: IslandCodec<FmtError> {
        IslandCodec(
            encode: { (_: FmtError, _: inout IslandWriter) throws(Panic) in },
            decode: { (_: inout IslandReader) throws(Panic) -> FmtError in FmtError() })
    }
}

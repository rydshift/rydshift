/// `char`: a Unicode scalar value.
public enum Char {
    /// The UTF-8 of `character`.
    static func utf8(_ character: Unicode.Scalar) -> [UInt8] {
        Array(Swift.String(Character(character)).utf8)
    }

    /// `character` as `Debug` writes it between `quote`s.
    static func escapedDebug(_ character: Unicode.Scalar, quote: Unicode.Scalar) -> [UInt8] {
        switch character {
        case quote: return [0x5C] + utf8(quote)
        case "\\": return Array("\\\\".utf8)
        case "\n": return Array("\\n".utf8)
        case "\r": return Array("\\r".utf8)
        case "\t": return Array("\\t".utf8)
        case "\0": return Array("\\0".utf8)
        default:
            if UnicodeTable.contains(UnicodeTables.ESCAPED, Int32(character.value)) {
                return Array("\\u{\(Swift.String(character.value, radix: 16))}".utf8)
            }
            return utf8(character)
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = Unicode.Scalar

        /// Rust's: its UTF-8 made a string.
        public static func _toString(_ value: Unicode.Scalar) throws(Panic) -> RustString {
            RustString(char: value)
        }

        public static func fmt(_ value: Unicode.Scalar, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            if formatter.width == nil && formatter.precision == nil {
                return try formatter.writeChar(value)
            }
            let width = formatter.width ?? 1
            let after: Swift.Int
            switch try formatter.padding(max(width - 1, 0), .left) {
            case .ok(let count): after = count
            case .err(let error): return .err(error)
            }
            if case .err(let error) = try formatter.writeChar(value) { return .err(error) }
            return try formatter.fills(after)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Unicode.Scalar

        public static func fmt(_ value: Unicode.Scalar, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            if case .err(let error) = try formatter.writeChar("'") { return .err(error) }
            // Rust's `EscapeDebug` writes a `char` that needs no escape by `write_char`.
            let escaped = escapedDebug(value, quote: "'")
            let body = escaped == utf8(value)
                ? try formatter.writeChar(value) : try formatter.writeStr(Str(bytes: escaped[...]))
            if case .err(let error) = body { return .err(error) }
            return try formatter.writeChar("'")
        }
    }
}

extension Char {
    /// `char::default`: the null character.
    public enum Default: DefaultWitness {
        public typealias Value = Unicode.Scalar

        public static func `default`() throws(Panic) -> Unicode.Scalar { "\0" }
    }

    /// `char::is_whitespace`: Unicode's `White_Space`.
    public static func isWhitespace(_ character: Unicode.Scalar) -> Swift.Bool {
        switch character.value {
        case 0x09...0x0D, 0x20, 0x85, 0xA0, 0x1680, 0x2000...0x200A, 0x2028, 0x2029, 0x202F,
            0x205F, 0x3000:
            return true
        default:
            return false
        }
    }
}

extension Char {
    /// `Ord` of `char`: the order of its scalars, and its own `clamp`, which panics where it is
    /// called, naming its bounds.
    public enum Ord: OrdWitness {
        public typealias Value = Unicode.Scalar
        public typealias Comparing = Ordered<Unicode.Scalar>

        public static func cmp(_ value: Unicode.Scalar, _ other: Unicode.Scalar) throws(Panic) -> Ordering {
            Ordering.of(value, other)
        }

        public static func clamp(
            _ value: Unicode.Scalar, _ low: Unicode.Scalar, _ high: Unicode.Scalar,
            at location: Location
        ) throws(Panic) -> Unicode.Scalar {
            if low > high {
                try Panics.raise(boundsReversed(low, high, Char.Debug.self), at: location)
            }
            if value < low { return low }
            if value > high { return high }
            return value
        }

        public static func clampDropping<Glue: DropGlue>(
            _ value: Unicode.Scalar, _ low: Unicode.Scalar, _ high: Unicode.Scalar,
            _ dropValue: Glue.Type, at location: Location
        ) throws(Panic) -> Unicode.Scalar where Glue.Value == Unicode.Scalar {
            try clamp(value, low, high, at: location)
        }
    }
}

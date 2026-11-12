/// Text as UTF-16, and UTF-16 as `char`s: `str::encode_utf16`, which gives each `char`'s units in
/// turn, and `char::decode_utf16`, which gives each `char` its units make, or the error of a
/// surrogate no other pairs with, as Rust's steps them.

/// `EncodeUtf16`: each `char`'s UTF-16 units, the second of a pair held for the next step.
public final class EncodeUtf16: Iter<UInt16> {
    let chars: Chars
    var extra: UInt16

    init(_ chars: Chars, extra: UInt16 = 0) {
        self.chars = chars
        self.extra = extra
    }

    override func nextImpl() throws(Panic) -> UInt16? {
        if extra != 0 {
            defer { extra = 0 }
            return extra
        }
        guard let character = try chars.next() else { return nil }
        let units = Swift.Array(Swift.String(Character(character)).utf16)
        if units.count == 2, let second = units.last { extra = second }
        return units.first
    }

    /// As Rust's: from the bytes it has left, at least one unit per three bytes.
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let bytes = chars.remaining
        let lower = (bytes + 2) / 3
        return extra == 0 ? (lower, bytes) : (lower + 1, bytes + 1)
    }

    public enum Clone: CloneWitness {
        public typealias Value = EncodeUtf16

        public static func clone(_ value: EncodeUtf16, at location: Location) throws(Panic) -> EncodeUtf16 {
            EncodeUtf16(Chars(as: value.chars), extra: value.extra)
        }
    }

    /// `EncodeUtf16 { .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = EncodeUtf16

        public static func fmt(_ value: EncodeUtf16, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("EncodeUtf16")).finishNonExhaustive()
        }
    }
}

extension Str {
    public func encodeUtf16() -> EncodeUtf16 { EncodeUtf16(Chars(self)) }
}

/// `DecodeUtf16Error`: a surrogate no other pairs with.
public struct DecodeUtf16Error: Equatable {
    let code: UInt16

    public func unpairedSurrogate() -> UInt16 { code }

    /// `#[derive(Debug)]`: `DecodeUtf16Error { code }`.
    public enum Debug: DebugWitness {
        public typealias Value = DecodeUtf16Error

        public static func fmt(_ value: DecodeUtf16Error, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("DecodeUtf16Error"), [(Str("code"), debugValue(value.code, Integer<UInt16>.Debug.self))])
        }
    }

    /// `unpaired surrogate found: {:x}`.
    public enum Display: DisplayWitness {
        public typealias Value = DecodeUtf16Error

        public static func fmt(_ value: DecodeUtf16Error, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str(bytes: Swift.Array("unpaired surrogate found: \(Swift.String(value.code, radix: 16))".utf8)[...]))
        }
    }

    public typealias Clone = Copied<DecodeUtf16Error>
    public typealias PartialEq = Primitive<DecodeUtf16Error>
}

/// `DecodeUtf16`: the `char`s its units make; a unit that ends no pair is held for the next step.
public final class DecodeUtf16: Iter<RustResult<Unicode.Scalar, DecodeUtf16Error>> {
    let units: Iter<UInt16>
    var buf: UInt16?

    init(_ units: Iter<UInt16>, buf: UInt16? = nil) {
        self.units = units
        self.buf = buf
    }

    override func nextImpl() throws(Panic) -> RustResult<Unicode.Scalar, DecodeUtf16Error>? {
        let unit: UInt16
        if let held = buf {
            buf = nil
            unit = held
        } else {
            guard let next = try units.next() else { return nil }
            unit = next
        }
        guard (0xD800...0xDFFF).contains(unit) else {
            return Unicode.Scalar(UInt32(unit)).map { (character: Unicode.Scalar) in .ok(character) }
        }
        if unit >= 0xDC00 { return .err(DecodeUtf16Error(code: unit)) }
        guard let second = try units.next() else { return .err(DecodeUtf16Error(code: unit)) }
        guard (0xDC00...0xDFFF).contains(second) else {
            buf = second
            return .err(DecodeUtf16Error(code: unit))
        }
        let value = ((UInt32(unit & 0x3FF) << 10) | UInt32(second & 0x3FF)) + 0x10000
        return Unicode.Scalar(value).map { (character: Unicode.Scalar) in .ok(character) }
    }

    /// As Rust's: half the units at least, and what the held unit adds.
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let (low, high) = try units.sizeHint()
        let (lowHeld, highHeld): (Swift.UInt, Swift.UInt) =
            switch buf {
            case nil: (0, 0)
            case let held? where held < 0xD800 || held > 0xDFFF: (1, 1)
            case let held? where held < 0xDC00: (0, 1)
            case .some: (1, 1)
            }
        return ((low + 1) / 2 + lowHeld, high.flatMap { (value: Swift.UInt) in value.addingReportingOverflow(highHeld).overflow ? nil : value + highHeld })
    }

    override func dropImpl() throws(Panic) { try units.drop() }

    /// `#[derive(Clone)]`: a clone of the units, and the unit it holds.
    public enum Clone<Units: CloneWitness>: CloneWitness where Units.Value == Iter<UInt16> {
        public typealias Value = DecodeUtf16

        public static func clone(_ value: DecodeUtf16, at location: Location) throws(Panic) -> DecodeUtf16 {
            DecodeUtf16(try Units.clone(value.units, at: location), buf: value.buf)
        }
    }

    /// `#[derive(Debug)]`: `DecodeUtf16 { iter, buf }`.
    public enum Debug<Units: DebugWitness>: DebugWitness where Units.Value == Iter<UInt16> {
        public typealias Value = DecodeUtf16

        public static func fmt(_ value: DecodeUtf16, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("DecodeUtf16"),
                [
                    (Str("iter"), debugValue(value.units, Units.self)),
                    (Str("buf"), debugValue(value.buf, Option<UInt16>.Debug<Integer<UInt16>.Debug>.self)),
                ])
        }
    }
}

extension Char {
    public static func decodeUtf16(_ units: Iter<UInt16>) -> DecodeUtf16 { DecodeUtf16(units) }
}

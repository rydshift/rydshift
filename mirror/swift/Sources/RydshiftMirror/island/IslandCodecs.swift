/// The codecs of what the runtime holds, each of the Swift type the program holds the Rust type
/// as. A number is its bytes, a `bool` one byte, a `char` its scalar as a `u32`.
public enum IslandCodecs {
    /// An integer, as its bytes.
    static func integer<Number: FixedWidthInteger>(_ type: Number.Type) -> IslandCodec<Number> {
        IslandCodec(
            encode: { (value: Number, writer: inout IslandWriter) throws(Panic) in
                writer.number(value)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Number in
                try reader.number(Number.self)
            })
    }

    public static var i8: IslandCodec<Int8> { integer(Int8.self) }
    public static var i16: IslandCodec<Int16> { integer(Int16.self) }
    public static var i32: IslandCodec<Int32> { integer(Int32.self) }
    public static var i64: IslandCodec<Int64> { integer(Int64.self) }
    public static var i128: IslandCodec<Int128> { integer(Int128.self) }
    /// The island is the program's own target, so its `isize` is as wide as Swift's `Int`.
    public static var isize: IslandCodec<Swift.Int> { integer(Swift.Int.self) }
    public static var u8: IslandCodec<UInt8> { integer(UInt8.self) }
    public static var u16: IslandCodec<UInt16> { integer(UInt16.self) }
    public static var u32: IslandCodec<UInt32> { integer(UInt32.self) }
    public static var u64: IslandCodec<UInt64> { integer(UInt64.self) }
    public static var u128: IslandCodec<UInt128> { integer(UInt128.self) }
    public static var usize: IslandCodec<Swift.UInt> { integer(Swift.UInt.self) }

    /// A float, as the bytes of its bits, so a zero keeps its sign and a NaN its payload.
    public static var f32: IslandCodec<Swift.Float> {
        IslandCodec(
            encode: { (value: Swift.Float, writer: inout IslandWriter) throws(Panic) in
                writer.number(value.bitPattern)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Swift.Float in
                Swift.Float(bitPattern: try reader.number(UInt32.self))
            })
    }

    public static var f64: IslandCodec<Swift.Double> {
        IslandCodec(
            encode: { (value: Swift.Double, writer: inout IslandWriter) throws(Panic) in
                writer.number(value.bitPattern)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Swift.Double in
                Swift.Double(bitPattern: try reader.number(UInt64.self))
            })
    }

    public static var bool: IslandCodec<Swift.Bool> {
        IslandCodec(
            encode: { (value: Swift.Bool, writer: inout IslandWriter) throws(Panic) in
                writer.bool(value)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Swift.Bool in
                let byte = try reader.number(UInt8.self)
                switch byte {
                case 0: return false
                case 1: return true
                default:
                    fatalError("rydshift: the byte \(byte) of the island's answer is not a bool")
                }
            })
    }

    /// A `char`. Bytes that are no scalar are a fault of the answer, which panics, never a crash.
    public static var char: IslandCodec<Unicode.Scalar> {
        IslandCodec(
            encode: { (value: Unicode.Scalar, writer: inout IslandWriter) throws(Panic) in
                writer.number(value.value)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Unicode.Scalar in
                let scalar = try reader.number(UInt32.self)
                guard let character = Unicode.Scalar(scalar) else {
                    fatalError("rydshift: 0x\(Swift.String(scalar, radix: 16)) in the island's answer is not a char")
                }
                return character
            })
    }

    /// A value of no bytes.
    public static var unit: IslandCodec<Void> {
        IslandCodec(
            encode: { (value: Void, writer: inout IslandWriter) throws(Panic) in },
            decode: { (reader: inout IslandReader) throws(Panic) -> Void in })
    }

    /// `!`, which has no values: none is ever written, and bytes that say they hold one are no
    /// message.
    public static var never: IslandCodec<Swift.Never> {
        IslandCodec(
            encode: { (value: Swift.Never, _: inout IslandWriter) throws(Panic) in },
            decode: { (_: inout IslandReader) throws(Panic) -> Swift.Never in
                Island.broken("a message of the island holds a value of a type that has none")
            })
    }

    /// A `PhantomData`, which holds no value of the type it marks: no bytes.
    public static var phantomData: IslandCodec<PhantomData> {
        IslandCodec(
            encode: { (value: PhantomData, writer: inout IslandWriter) throws(Panic) in },
            decode: { (reader: inout IslandReader) throws(Panic) -> PhantomData in PhantomData() })
    }

    /// A value that stays in the island, as the bytes of its address, the island's `usize`.
    public static var handle: IslandCodec<IslandHandle> {
        IslandCodec(
            encode: { (value: IslandHandle, writer: inout IslandWriter) throws(Panic) in
                writer.parts += 1
                writer.number(value.address)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> IslandHandle in
                reader.parts += 1
                return IslandHandle(address: try reader.number(Swift.UInt.self))
            })
    }

    /// A value that stays in the island whose size only a pointer knows, as its address and that
    /// pointer's metadata, each the island's `usize`.
    public static var wideHandle: IslandCodec<IslandWideHandle> {
        IslandCodec(
            encode: { (value: IslandWideHandle, writer: inout IslandWriter) throws(Panic) in
                writer.parts += 1
                writer.number(value.address)
                writer.number(value.extent)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> IslandWideHandle in
                reader.parts += 1
                let address = try reader.number(Swift.UInt.self)
                return IslandWideHandle(address: address, extent: try reader.number(Swift.UInt.self))
            },
            extent: { (value: IslandWideHandle) -> Swift.UInt in value.extent })
    }

    /// A slice of values that stay in the island, as where its elements are and how many, each
    /// the island's `usize`.
    public static var handleElements: IslandCodec<IslandElements> {
        IslandCodec(
            encode: { (value: IslandElements, writer: inout IslandWriter) throws(Panic) in
                writer.number(value.start)
                writer.number(value.length)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> IslandElements in
                let start = try reader.number(Swift.UInt.self)
                return IslandElements(start: start, length: try reader.number(Swift.UInt.self))
            })
    }
}

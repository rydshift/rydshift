/// `Hasher` of `Value`: the methods a hasher of the program's overrides are its witness's, and
/// each other is Rust's default, so a hasher is asked what Rust's would be asked. A signed integer
/// is written as the unsigned one of its width, an unsigned one as its bytes in little-endian
/// order, text as its bytes and `0xff`, a length as a `usize`. A hasher is a value, so each method
/// is handed the place of it, its `&mut self`.
public protocol HasherWitness {
    associatedtype Value
    static func write(_ hasher: MutRef<Value>, _ bytes: ArraySlice<UInt8>) throws(Panic)
    static func finish(_ hasher: Value) throws(Panic) -> UInt64
    static func writeU8(_ hasher: MutRef<Value>, _ value: UInt8) throws(Panic)
    static func writeU16(_ hasher: MutRef<Value>, _ value: UInt16) throws(Panic)
    static func writeU32(_ hasher: MutRef<Value>, _ value: UInt32) throws(Panic)
    static func writeU64(_ hasher: MutRef<Value>, _ value: UInt64) throws(Panic)
    static func writeU128(_ hasher: MutRef<Value>, _ value: UInt128) throws(Panic)
    static func writeUsize(_ hasher: MutRef<Value>, _ value: Swift.UInt) throws(Panic)
    static func writeI8(_ hasher: MutRef<Value>, _ value: Int8) throws(Panic)
    static func writeI16(_ hasher: MutRef<Value>, _ value: Int16) throws(Panic)
    static func writeI32(_ hasher: MutRef<Value>, _ value: Int32) throws(Panic)
    static func writeI64(_ hasher: MutRef<Value>, _ value: Int64) throws(Panic)
    static func writeI128(_ hasher: MutRef<Value>, _ value: Int128) throws(Panic)
    static func writeIsize(_ hasher: MutRef<Value>, _ value: Swift.Int) throws(Panic)
    static func writeLengthPrefix(_ hasher: MutRef<Value>, _ length: Swift.UInt) throws(Panic)
    static func writeStr(_ hasher: MutRef<Value>, _ text: Str) throws(Panic)
    /// The drop of a hasher, which a hasher of the program's with glue has: code that builds one
    /// drops it once it is finished.
    static func _dropValue(_ hasher: Value) throws(Panic)
}

/// The bytes of `value`, least significant first.
func littleEndian<Number: FixedWidthInteger>(_ value: Number) -> [UInt8] {
    (0..<(Number.bitWidth / 8)).map { (index: Swift.Int) in UInt8(truncatingIfNeeded: value >> (index * 8)) }
}

extension HasherWitness {
    public static func _dropValue(_ hasher: Value) throws(Panic) {}

    public static func writeU8(_ hasher: MutRef<Value>, _ value: UInt8) throws(Panic) {
        try write(hasher, [value][...])
    }

    public static func writeU16(_ hasher: MutRef<Value>, _ value: UInt16) throws(Panic) {
        try write(hasher, littleEndian(value)[...])
    }

    public static func writeU32(_ hasher: MutRef<Value>, _ value: UInt32) throws(Panic) {
        try write(hasher, littleEndian(value)[...])
    }

    public static func writeU64(_ hasher: MutRef<Value>, _ value: UInt64) throws(Panic) {
        try write(hasher, littleEndian(value)[...])
    }

    public static func writeU128(_ hasher: MutRef<Value>, _ value: UInt128) throws(Panic) {
        try write(hasher, littleEndian(value)[...])
    }

    public static func writeUsize(_ hasher: MutRef<Value>, _ value: Swift.UInt) throws(Panic) {
        try write(hasher, littleEndian(value)[...])
    }

    public static func writeI8(_ hasher: MutRef<Value>, _ value: Int8) throws(Panic) {
        try writeU8(hasher, UInt8(bitPattern: value))
    }

    public static func writeI16(_ hasher: MutRef<Value>, _ value: Int16) throws(Panic) {
        try writeU16(hasher, UInt16(bitPattern: value))
    }

    public static func writeI32(_ hasher: MutRef<Value>, _ value: Int32) throws(Panic) {
        try writeU32(hasher, UInt32(bitPattern: value))
    }

    public static func writeI64(_ hasher: MutRef<Value>, _ value: Int64) throws(Panic) {
        try writeU64(hasher, UInt64(bitPattern: value))
    }

    public static func writeI128(_ hasher: MutRef<Value>, _ value: Int128) throws(Panic) {
        try writeU128(hasher, UInt128(bitPattern: value))
    }

    public static func writeIsize(_ hasher: MutRef<Value>, _ value: Swift.Int) throws(Panic) {
        try writeUsize(hasher, Swift.UInt(bitPattern: value))
    }

    public static func writeLengthPrefix(_ hasher: MutRef<Value>, _ length: Swift.UInt) throws(Panic) {
        try writeUsize(hasher, length)
    }

    public static func writeStr(_ hasher: MutRef<Value>, _ text: Str) throws(Panic) {
        try write(hasher, text.bytes)
        try writeU8(hasher, 0xFF)
    }
}

/// `Hash` of `Value`: written into a hasher by the hasher's witness. A slice of values is each
/// of them hashed in turn, unless the type writes them otherwise, as an integer does.
public protocol HashWitness {
    associatedtype Value
    static func hash<State, Hashing: HasherWitness>(
        _ value: Value, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State
    static func hashSlice<State, Hashing: HasherWitness>(
        _ values: ArraySlice<Value>, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State
}

extension HashWitness {
    public static func hashSlice<State, Hashing: HasherWitness>(
        _ values: ArraySlice<Value>, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        for value in values { try hash(value, state, hashing) }
    }
}

/// `std::hash::DefaultHasher`: SipHash-1-3 with both keys zero, as `DefaultHasher::new` makes
/// it, which takes its message as one stream of bytes however it is cut into writes.
public struct DefaultHasher {
    var k0: UInt64 = 0
    var k1: UInt64 = 0
    var v0: UInt64 = 0x736f_6d65_7073_6575
    var v1: UInt64 = 0x646f_7261_6e64_6f6d
    var v2: UInt64 = 0x6c79_6765_6e65_7261
    var v3: UInt64 = 0x7465_6462_7974_6573
    /// How many bytes it has taken.
    var length: UInt64 = 0
    /// The bytes of the word it has not compressed yet, the first lowest.
    var tail: UInt64 = 0
    var waiting: UInt64 = 0

    /// `DefaultHasher::new`.
    public init() {}

    /// SipHash-1-3 keyed with `k0` and `k1`, as a `RandomState` makes its hashers.
    init(k0: UInt64, k1: UInt64) {
        self.k0 = k0
        self.k1 = k1
        v0 ^= k0
        v1 ^= k1
        v2 ^= k0
        v3 ^= k1
    }

    static func rotated(_ value: UInt64, _ bits: UInt64) -> UInt64 {
        value << bits | value >> (64 - bits)
    }

    /// One round of SipHash.
    mutating func round() {
        v0 = v0 &+ v1
        v2 = v2 &+ v3
        v1 = DefaultHasher.rotated(v1, 13) ^ v0
        v3 = DefaultHasher.rotated(v3, 16) ^ v2
        v0 = DefaultHasher.rotated(v0, 32)
        v2 = v2 &+ v1
        v0 = v0 &+ v3
        v1 = DefaultHasher.rotated(v1, 17) ^ v2
        v3 = DefaultHasher.rotated(v3, 21) ^ v0
        v2 = DefaultHasher.rotated(v2, 32)
    }

    mutating func taken(_ byte: UInt8) {
        tail |= UInt64(byte) << (waiting * 8)
        waiting += 1
        length &+= 1
        if waiting == 8 {
            v3 ^= tail
            round()
            v0 ^= tail
            tail = 0
            waiting = 0
        }
    }

    mutating func taken(_ bytes: ArraySlice<UInt8>) {
        for byte in bytes { taken(byte) }
    }

    /// The bytes of `value`, least significant first, as `write` of its `to_ne_bytes` takes them.
    mutating func taken<Number: FixedWidthInteger>(integer value: Number) {
        for index in 0..<(Number.bitWidth / 8) { taken(UInt8(truncatingIfNeeded: value >> (index * 8))) }
    }

    var finished: UInt64 {
        var state = self
        let last = (length & 0xFF) << 56 | tail
        state.v3 ^= last
        state.round()
        state.v0 ^= last
        state.v2 ^= 0xFF
        state.round()
        state.round()
        state.round()
        return state.v0 ^ state.v1 ^ state.v2 ^ state.v3
    }

    public enum Hasher: HasherWitness {
        public typealias Value = DefaultHasher

        public static func write(_ hasher: MutRef<DefaultHasher>, _ bytes: ArraySlice<UInt8>) throws(Panic) {
            var state = hasher.value
            state.taken(bytes)
            hasher.value = state
        }

        public static func finish(_ hasher: DefaultHasher) throws(Panic) -> UInt64 {
            hasher.finished
        }

        static func integer<Number: FixedWidthInteger>(_ hasher: MutRef<DefaultHasher>, _ value: Number) {
            var state = hasher.value
            state.taken(integer: value)
            hasher.value = state
        }

        public static func writeU8(_ hasher: MutRef<DefaultHasher>, _ value: UInt8) throws(Panic) {
            integer(hasher, value)
        }

        public static func writeU16(_ hasher: MutRef<DefaultHasher>, _ value: UInt16) throws(Panic) {
            integer(hasher, value)
        }

        public static func writeU32(_ hasher: MutRef<DefaultHasher>, _ value: UInt32) throws(Panic) {
            integer(hasher, value)
        }

        public static func writeU64(_ hasher: MutRef<DefaultHasher>, _ value: UInt64) throws(Panic) {
            integer(hasher, value)
        }

        public static func writeU128(_ hasher: MutRef<DefaultHasher>, _ value: UInt128) throws(Panic) {
            integer(hasher, value)
        }

        public static func writeUsize(_ hasher: MutRef<DefaultHasher>, _ value: Swift.UInt) throws(Panic) {
            integer(hasher, value)
        }
    }

    /// The nested private SipHash state Rust exposes through `DefaultHasher`'s `Debug`.
    public enum Debug: DebugWitness {
        public typealias Value = DefaultHasher

        public static func fmt(
            _ value: DefaultHasher, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            func integer(_ number: UInt64) -> DynDebug {
                DynDebug { (inner: Formatter) throws(Panic) in
                    try Integer<UInt64>.Debug.fmt(number, inner)
                }
            }
            let state = DynDebug { (inner: Formatter) throws(Panic) in
                try Formatter.debugStruct(
                    inner, Str("State"),
                    [
                        (Str("v0"), integer(value.v0)),
                        (Str("v2"), integer(value.v2)),
                        (Str("v1"), integer(value.v1)),
                        (Str("v3"), integer(value.v3)),
                    ])
            }
            let marker = DynDebug { (inner: Formatter) throws(Panic) in
                try inner.writeStr(Str("PhantomData<core::hash::sip::Sip13Rounds>"))
            }
            let hasher = DynDebug { (inner: Formatter) throws(Panic) in
                try Formatter.debugStruct(
                    inner, Str("Hasher"),
                    [
                        (Str("k0"), integer(value.k0)),
                        (Str("k1"), integer(value.k1)),
                        (Str("length"), integer(value.length)),
                        (Str("state"), state),
                        (Str("tail"), integer(value.tail)),
                        (Str("ntail"), integer(value.waiting)),
                        (Str("_marker"), marker),
                    ])
            }
            let sip = DynDebug { (inner: Formatter) throws(Panic) in
                try Formatter.debugStruct(inner, Str("SipHasher13"), [(Str("hasher"), hasher)])
            }
            return try Formatter.debugTuple(formatter, Str("DefaultHasher"), [sip])
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = DefaultHasher

        public static func `default`() throws(Panic) -> DefaultHasher { DefaultHasher() }
    }
}

extension MutRef {
    /// `impl Hasher for &mut H`: each method is the borrowed hasher's.
    public enum Hasher<Inner: HasherWitness>: HasherWitness where Inner.Value == Element {
        public typealias Value = MutRef<Element>

        public static func write(_ hasher: MutRef<MutRef<Element>>, _ bytes: ArraySlice<UInt8>) throws(Panic) {
            try Inner.write(hasher.value, bytes)
        }

        public static func finish(_ hasher: MutRef<Element>) throws(Panic) -> UInt64 {
            try Inner.finish(hasher.value)
        }

        public static func writeU8(_ hasher: MutRef<MutRef<Element>>, _ value: UInt8) throws(Panic) {
            try Inner.writeU8(hasher.value, value)
        }

        public static func writeU16(_ hasher: MutRef<MutRef<Element>>, _ value: UInt16) throws(Panic) {
            try Inner.writeU16(hasher.value, value)
        }

        public static func writeU32(_ hasher: MutRef<MutRef<Element>>, _ value: UInt32) throws(Panic) {
            try Inner.writeU32(hasher.value, value)
        }

        public static func writeU64(_ hasher: MutRef<MutRef<Element>>, _ value: UInt64) throws(Panic) {
            try Inner.writeU64(hasher.value, value)
        }

        public static func writeU128(_ hasher: MutRef<MutRef<Element>>, _ value: UInt128) throws(Panic) {
            try Inner.writeU128(hasher.value, value)
        }

        public static func writeUsize(_ hasher: MutRef<MutRef<Element>>, _ value: Swift.UInt) throws(Panic) {
            try Inner.writeUsize(hasher.value, value)
        }

        public static func writeI8(_ hasher: MutRef<MutRef<Element>>, _ value: Int8) throws(Panic) {
            try Inner.writeI8(hasher.value, value)
        }

        public static func writeI16(_ hasher: MutRef<MutRef<Element>>, _ value: Int16) throws(Panic) {
            try Inner.writeI16(hasher.value, value)
        }

        public static func writeI32(_ hasher: MutRef<MutRef<Element>>, _ value: Int32) throws(Panic) {
            try Inner.writeI32(hasher.value, value)
        }

        public static func writeI64(_ hasher: MutRef<MutRef<Element>>, _ value: Int64) throws(Panic) {
            try Inner.writeI64(hasher.value, value)
        }

        public static func writeI128(_ hasher: MutRef<MutRef<Element>>, _ value: Int128) throws(Panic) {
            try Inner.writeI128(hasher.value, value)
        }

        public static func writeIsize(_ hasher: MutRef<MutRef<Element>>, _ value: Swift.Int) throws(Panic) {
            try Inner.writeIsize(hasher.value, value)
        }

        public static func writeLengthPrefix(_ hasher: MutRef<MutRef<Element>>, _ value: Swift.UInt) throws(Panic) {
            try Inner.writeLengthPrefix(hasher.value, value)
        }

        public static func writeStr(_ hasher: MutRef<MutRef<Element>>, _ value: Str) throws(Panic) {
            try Inner.writeStr(hasher.value, value)
        }
    }
}

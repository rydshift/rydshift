/// `dyn Hasher`: each call is dispatched through the witness of the concrete mutable hasher the
/// object borrows. The witness supplies Rust's default methods where the impl does not override
/// them.
public struct DynHasher: PlacedObject {
    public var placeAddress: PlaceAddress?
    let writeCall: (ArraySlice<UInt8>) throws(Panic) -> Void
    let finishCall: () throws(Panic) -> UInt64
    let writeU8Call: (UInt8) throws(Panic) -> Void
    let writeU16Call: (UInt16) throws(Panic) -> Void
    let writeU32Call: (UInt32) throws(Panic) -> Void
    let writeU64Call: (UInt64) throws(Panic) -> Void
    let writeU128Call: (UInt128) throws(Panic) -> Void
    let writeUsizeCall: (Swift.UInt) throws(Panic) -> Void
    let writeI8Call: (Int8) throws(Panic) -> Void
    let writeI16Call: (Int16) throws(Panic) -> Void
    let writeI32Call: (Int32) throws(Panic) -> Void
    let writeI64Call: (Int64) throws(Panic) -> Void
    let writeI128Call: (Int128) throws(Panic) -> Void
    let writeIsizeCall: (Swift.Int) throws(Panic) -> Void
    let writeLengthPrefixCall: (Swift.UInt) throws(Panic) -> Void
    let writeStrCall: (Str) throws(Panic) -> Void
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Hashing: HasherWitness>(
        _ hasher: MutRef<Hashing.Value>,
        _ hashing: Hashing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        writeCall = { (bytes: ArraySlice<UInt8>) throws(Panic) in try Hashing.write(hasher, bytes) }
        finishCall = { () throws(Panic) in try Hashing.finish(hasher.value) }
        writeU8Call = { (value: UInt8) throws(Panic) in try Hashing.writeU8(hasher, value) }
        writeU16Call = { (value: UInt16) throws(Panic) in try Hashing.writeU16(hasher, value) }
        writeU32Call = { (value: UInt32) throws(Panic) in try Hashing.writeU32(hasher, value) }
        writeU64Call = { (value: UInt64) throws(Panic) in try Hashing.writeU64(hasher, value) }
        writeU128Call = { (value: UInt128) throws(Panic) in try Hashing.writeU128(hasher, value) }
        writeUsizeCall = { (value: Swift.UInt) throws(Panic) in try Hashing.writeUsize(hasher, value) }
        writeI8Call = { (value: Int8) throws(Panic) in try Hashing.writeI8(hasher, value) }
        writeI16Call = { (value: Int16) throws(Panic) in try Hashing.writeI16(hasher, value) }
        writeI32Call = { (value: Int32) throws(Panic) in try Hashing.writeI32(hasher, value) }
        writeI64Call = { (value: Int64) throws(Panic) in try Hashing.writeI64(hasher, value) }
        writeI128Call = { (value: Int128) throws(Panic) in try Hashing.writeI128(hasher, value) }
        writeIsizeCall = { (value: Swift.Int) throws(Panic) in try Hashing.writeIsize(hasher, value) }
        writeLengthPrefixCall = { (value: Swift.UInt) throws(Panic) in
            try Hashing.writeLengthPrefix(hasher, value)
        }
        writeStrCall = { (value: Str) throws(Panic) in try Hashing.writeStr(hasher, value) }
        self.glue = glue
        self.layout = layout
    }

    /// A shared `dyn Hasher` can call only `finish`; its place still supplies the complete vtable.
    public static func shared<Hashing: HasherWitness>(
        _ value: Hashing.Value,
        _ hashing: Hashing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynHasher {
        var held = value
        let place = MutRef<Hashing.Value>(
            get: { held },
            set: { (written: Hashing.Value) in held = written }
        )
        return DynHasher(place, hashing, glue, layout)
    }

    /// A boxed object changes the value held by its box and owns its glue.
    public static func boxed<Hashing: HasherWitness>(
        _ value: Box<Hashing.Value>,
        _ hashing: Hashing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynHasher {
        let place = MutRef<Hashing.Value>(
            get: { value.value },
            set: { (written: Hashing.Value) in value.value = written }
        )
        return DynHasher(place, hashing, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    public enum Hasher: HasherWitness {
        public typealias Value = DynHasher

        public static func write(_ hasher: MutRef<DynHasher>, _ bytes: ArraySlice<UInt8>) throws(Panic) {
            try write(hasher.value, bytes)
        }

        public static func write(_ hasher: DynHasher, _ bytes: ArraySlice<UInt8>) throws(Panic) {
            try hasher.writeCall(bytes)
        }

        public static func finish(_ hasher: DynHasher) throws(Panic) -> UInt64 {
            try hasher.finishCall()
        }

        public static func writeU8(_ hasher: MutRef<DynHasher>, _ value: UInt8) throws(Panic) {
            try writeU8(hasher.value, value)
        }

        public static func writeU8(_ hasher: DynHasher, _ value: UInt8) throws(Panic) {
            try hasher.writeU8Call(value)
        }

        public static func writeU16(_ hasher: MutRef<DynHasher>, _ value: UInt16) throws(Panic) {
            try writeU16(hasher.value, value)
        }

        public static func writeU16(_ hasher: DynHasher, _ value: UInt16) throws(Panic) {
            try hasher.writeU16Call(value)
        }

        public static func writeU32(_ hasher: MutRef<DynHasher>, _ value: UInt32) throws(Panic) {
            try writeU32(hasher.value, value)
        }

        public static func writeU32(_ hasher: DynHasher, _ value: UInt32) throws(Panic) {
            try hasher.writeU32Call(value)
        }

        public static func writeU64(_ hasher: MutRef<DynHasher>, _ value: UInt64) throws(Panic) {
            try writeU64(hasher.value, value)
        }

        public static func writeU64(_ hasher: DynHasher, _ value: UInt64) throws(Panic) {
            try hasher.writeU64Call(value)
        }

        public static func writeU128(_ hasher: MutRef<DynHasher>, _ value: UInt128) throws(Panic) {
            try writeU128(hasher.value, value)
        }

        public static func writeU128(_ hasher: DynHasher, _ value: UInt128) throws(Panic) {
            try hasher.writeU128Call(value)
        }

        public static func writeUsize(_ hasher: MutRef<DynHasher>, _ value: Swift.UInt) throws(Panic) {
            try writeUsize(hasher.value, value)
        }

        public static func writeUsize(_ hasher: DynHasher, _ value: Swift.UInt) throws(Panic) {
            try hasher.writeUsizeCall(value)
        }

        public static func writeI8(_ hasher: MutRef<DynHasher>, _ value: Int8) throws(Panic) {
            try writeI8(hasher.value, value)
        }

        public static func writeI8(_ hasher: DynHasher, _ value: Int8) throws(Panic) {
            try hasher.writeI8Call(value)
        }

        public static func writeI16(_ hasher: MutRef<DynHasher>, _ value: Int16) throws(Panic) {
            try writeI16(hasher.value, value)
        }

        public static func writeI16(_ hasher: DynHasher, _ value: Int16) throws(Panic) {
            try hasher.writeI16Call(value)
        }

        public static func writeI32(_ hasher: MutRef<DynHasher>, _ value: Int32) throws(Panic) {
            try writeI32(hasher.value, value)
        }

        public static func writeI32(_ hasher: DynHasher, _ value: Int32) throws(Panic) {
            try hasher.writeI32Call(value)
        }

        public static func writeI64(_ hasher: MutRef<DynHasher>, _ value: Int64) throws(Panic) {
            try writeI64(hasher.value, value)
        }

        public static func writeI64(_ hasher: DynHasher, _ value: Int64) throws(Panic) {
            try hasher.writeI64Call(value)
        }

        public static func writeI128(_ hasher: MutRef<DynHasher>, _ value: Int128) throws(Panic) {
            try writeI128(hasher.value, value)
        }

        public static func writeI128(_ hasher: DynHasher, _ value: Int128) throws(Panic) {
            try hasher.writeI128Call(value)
        }

        public static func writeIsize(_ hasher: MutRef<DynHasher>, _ value: Swift.Int) throws(Panic) {
            try writeIsize(hasher.value, value)
        }

        public static func writeIsize(_ hasher: DynHasher, _ value: Swift.Int) throws(Panic) {
            try hasher.writeIsizeCall(value)
        }

        public static func writeLengthPrefix(_ hasher: MutRef<DynHasher>, _ value: Swift.UInt) throws(Panic) {
            try writeLengthPrefix(hasher.value, value)
        }

        public static func writeLengthPrefix(_ hasher: DynHasher, _ value: Swift.UInt) throws(Panic) {
            try hasher.writeLengthPrefixCall(value)
        }

        public static func writeStr(_ hasher: MutRef<DynHasher>, _ value: Str) throws(Panic) {
            try writeStr(hasher.value, value)
        }

        public static func writeStr(_ hasher: DynHasher, _ value: Str) throws(Panic) {
            try hasher.writeStrCall(value)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

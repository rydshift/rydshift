extension Box {
    /// `impl Hasher for Box<H>`: each method is the boxed hasher's.
    public enum Hasher<Inner: HasherWitness>: HasherWitness where Inner.Value == Subject {
        public typealias Value = Box<Subject>

        public static func finish(_ hasher: Box<Subject>) throws(Panic) -> UInt64 {
            try Inner.finish(hasher.value)
        }

        public static func write(_ hasher: MutRef<Box<Subject>>, _ bytes: ArraySlice<UInt8>) throws(Panic) {
            try Inner.write(DerefMutPlace.derefMut(hasher), bytes)
        }

        public static func writeU8(_ hasher: MutRef<Box<Subject>>, _ value: UInt8) throws(Panic) {
            try Inner.writeU8(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeU16(_ hasher: MutRef<Box<Subject>>, _ value: UInt16) throws(Panic) {
            try Inner.writeU16(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeU32(_ hasher: MutRef<Box<Subject>>, _ value: UInt32) throws(Panic) {
            try Inner.writeU32(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeU64(_ hasher: MutRef<Box<Subject>>, _ value: UInt64) throws(Panic) {
            try Inner.writeU64(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeU128(_ hasher: MutRef<Box<Subject>>, _ value: UInt128) throws(Panic) {
            try Inner.writeU128(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeUsize(_ hasher: MutRef<Box<Subject>>, _ value: Swift.UInt) throws(Panic) {
            try Inner.writeUsize(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeI8(_ hasher: MutRef<Box<Subject>>, _ value: Int8) throws(Panic) {
            try Inner.writeI8(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeI16(_ hasher: MutRef<Box<Subject>>, _ value: Int16) throws(Panic) {
            try Inner.writeI16(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeI32(_ hasher: MutRef<Box<Subject>>, _ value: Int32) throws(Panic) {
            try Inner.writeI32(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeI64(_ hasher: MutRef<Box<Subject>>, _ value: Int64) throws(Panic) {
            try Inner.writeI64(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeI128(_ hasher: MutRef<Box<Subject>>, _ value: Int128) throws(Panic) {
            try Inner.writeI128(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeIsize(_ hasher: MutRef<Box<Subject>>, _ value: Swift.Int) throws(Panic) {
            try Inner.writeIsize(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeLengthPrefix(_ hasher: MutRef<Box<Subject>>, _ value: Swift.UInt) throws(Panic) {
            try Inner.writeLengthPrefix(DerefMutPlace.derefMut(hasher), value)
        }

        public static func writeStr(_ hasher: MutRef<Box<Subject>>, _ value: Str) throws(Panic) {
            try Inner.writeStr(DerefMutPlace.derefMut(hasher), value)
        }
    }
}

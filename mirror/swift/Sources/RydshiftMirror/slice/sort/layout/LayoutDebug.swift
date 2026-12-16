// `Debug`, `PartialEq` and `Hash` of `alloc::Layout`, which Rust derives: its size, and its
// alignment, which `Debug` writes as `Alignment` does, the power of two beside its exponent.

extension RustLayout {
    public enum Debug: DebugWitness {
        public typealias Value = RustLayout

        public static func fmt(_ value: RustLayout, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Layout"),
                [
                    (
                        Str("size"),
                        DynDebug { (field: Formatter) throws(Panic) in
                            try Integer<Swift.UInt>.Debug.fmt(Swift.UInt(value.size), field)
                        }
                    ),
                    (
                        Str("align"),
                        DynDebug { (field: Formatter) throws(Panic) in try alignment(value.align, field) }
                    ),
                ])
        }

        /// `Alignment`'s `Debug`: `8 (1 << 3)`, each number written with the formatter's options.
        private static func alignment(_ align: Swift.Int, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try Integer<Swift.UInt>.Debug.fmt(Swift.UInt(align), formatter) {
                return .err(error)
            }
            if case .err(let error) = try formatter.writeStr(Str(" (1 << ")) { return .err(error) }
            let exponent = Swift.UInt32(Swift.UInt(align).trailingZeroBitCount)
            if case .err(let error) = try Integer<Swift.UInt32>.Debug.fmt(exponent, formatter) {
                return .err(error)
            }
            return try formatter.writeStr(Str(")"))
        }
    }
}

/// The alignment hashes as the `usize` it is.
extension RustLayout {
    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustLayout
        public typealias Other = RustLayout

        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: RustLayout, _ other: RustLayout, at location: Location) throws(Panic) -> Swift.Bool {
            value.size == other.size && value.align == other.align
        }
    }

    public enum Hash: HashWitness {
        public typealias Value = RustLayout

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustLayout, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeUsize(state, Swift.UInt(value.size))
            try Hashing.writeUsize(state, Swift.UInt(value.align))
        }
    }
}

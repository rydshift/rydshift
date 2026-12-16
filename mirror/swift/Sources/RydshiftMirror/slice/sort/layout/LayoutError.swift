// `alloc::LayoutError`, which holds nothing and is held as `Void`: the witnesses of its derived
// `Debug` and `PartialEq` and of its `Display`.

public enum LayoutError {
    public enum Debug: DebugWitness {
        public typealias Value = Void

        public static func fmt(_ value: Void, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("LayoutError"))
        }
    }

    /// Its message, written unpadded.
    public enum Display: DisplayWitness {
        public typealias Value = Void

        public static func fmt(_ value: Void, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("invalid parameters to Layout::from_size_align"))
        }
    }

    /// Every one is equal.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = Void
        public typealias Other = Void

        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: Void, _ other: Void, at location: Location) throws(Panic) -> Swift.Bool {
            true
        }
    }
}

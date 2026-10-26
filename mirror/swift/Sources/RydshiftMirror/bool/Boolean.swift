/// `bool`.
public enum Boolean {
    public enum Display: DisplayWitness, DebugWitness {
        public typealias Value = Swift.Bool

        public static func fmt(_ value: Swift.Bool, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array((value ? "true" : "false").utf8))
        }
    }

    public typealias Debug = Display

    public enum Default: DefaultWitness {
        public typealias Value = Swift.Bool

        public static func `default`() throws(Panic) -> Swift.Bool { false }
    }
}

/// `()`.
public enum Unit {
    public enum Debug: DebugWitness {
        public typealias Value = ()

        public static func fmt(_ value: (), _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Array("()".utf8))
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = ()

        public static func `default`() throws(Panic) {}
    }
}

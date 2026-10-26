/// `bool`.
public enum Boolean {
    public enum Display {
        public static func fmt(_ value: Swift.Bool, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array((value ? "true" : "false").utf8))
        }
    }

    public typealias Debug = Display
}

/// `()`.
public enum Unit {
    public enum Debug {
        public static func fmt(_ value: (), _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Array("()".utf8))
        }
    }
}

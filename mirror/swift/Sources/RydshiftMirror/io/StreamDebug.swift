// `Debug` of the output streams and their locks: each its name, and nothing of what it shares or
// holds, as Rust's writes it.

extension Stdout {
    public enum Debug: DebugWitness {
        public typealias Value = Stdout

        public static func fmt(_ value: Stdout, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Stdout")).finishNonExhaustive()
        }
    }
}

extension Stderr {
    public enum Debug: DebugWitness {
        public typealias Value = Stderr

        public static func fmt(_ value: Stderr, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Stderr")).finishNonExhaustive()
        }
    }
}

extension StdoutLock {
    public enum Debug: DebugWitness {
        public typealias Value = StdoutLock

        public static func fmt(_ value: StdoutLock, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("StdoutLock")).finishNonExhaustive()
        }
    }
}

extension StderrLock {
    public enum Debug: DebugWitness {
        public typealias Value = StderrLock

        public static func fmt(_ value: StderrLock, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("StderrLock")).finishNonExhaustive()
        }
    }
}

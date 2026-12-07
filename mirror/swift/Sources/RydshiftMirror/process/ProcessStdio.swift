/// `process::Stdio`: what a stream of a child is.
public enum ProcessStdio: Sendable {
    case inherit
    case piped
    case null

    /// `Stdio { .. }`, which says nothing of the stream.
    public enum Debug: DebugWitness {
        public typealias Value = ProcessStdio

        public static func fmt(_ value: ProcessStdio, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Stdio")).finishNonExhaustive()
        }
    }

    /// The name the platform's `Stdio` derives its `Debug` as, for the stream it stands for.
    var platformName: Swift.String {
        switch self {
        case .inherit: return "Inherit"
        case .piped: return "MakePipe"
        case .null: return "Null"
        }
    }
}

extension Process {
    public static func stdioInherit() -> ProcessStdio { .inherit }
    public static func stdioPiped() -> ProcessStdio { .piped }
    public static func stdioNull() -> ProcessStdio { .null }
}

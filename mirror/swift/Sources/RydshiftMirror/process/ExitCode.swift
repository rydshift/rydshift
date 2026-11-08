/// `process::ExitCode`: the status a process ends with, Unix's `u8`.
public struct ExitCode: Equatable, Sendable {
    let code: UInt8

    public static let SUCCESS = ExitCode(code: 0)
    public static let FAILURE = ExitCode(code: 1)

    /// `From<u8>`.
    public static func from(_ code: UInt8) -> ExitCode {
        ExitCode(code: code)
    }

    /// As its derive writes it: a tuple struct of Unix's status, itself a tuple struct.
    public enum Debug: DebugWitness {
        public typealias Value = ExitCode

        public static func fmt(_ value: ExitCode, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("ExitCode"),
                [
                    DynDebug { (status: Formatter) throws(Panic) in
                        try Formatter.debugTuple(
                            status, Str("unix_exit_status"),
                            [
                                DynDebug { (inner: Formatter) throws(Panic) in
                                    try Integer<UInt8>.Debug.fmt(value.code, inner)
                                }
                            ])
                    }
                ])
        }
    }

    public typealias Clone = Copied<ExitCode>
    public typealias Copy = Copied<ExitCode>
    public typealias PartialEq = Primitive<ExitCode>

    public enum Default: DefaultWitness {
        public typealias Value = ExitCode

        public static func `default`() throws(Panic) -> ExitCode { .SUCCESS }
    }
}

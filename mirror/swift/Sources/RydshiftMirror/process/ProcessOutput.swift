/// `process::Output`: a finished child's status and what it wrote to each stream it was piped.
public struct ProcessOutput {
    public var status: ProcessExitStatus
    public var stdout: Vec<UInt8>
    public var stderr: Vec<UInt8>

    public init(status: ProcessExitStatus, stdout: Vec<UInt8>, stderr: Vec<UInt8>) {
        self.status = status
        self.stdout = stdout
        self.stderr = stderr
    }

    /// What a child wrote, as `Output`'s `Debug` shows it: its text where it is UTF-8, and its
    /// bytes otherwise.
    static func written(_ bytes: Vec<UInt8>) -> DynDebug {
        DynDebug { (formatter: Formatter) throws(Panic) in
            if Swift.String(validating: bytes.elements, as: UTF8.self) != nil {
                return try Str.Debug.fmt(Str(bytes: bytes.elements[...]), formatter)
            }
            let list = try formatter.debugList()
            for byte in bytes.elements {
                try list.entry(DynDebug { (inner: Formatter) throws(Panic) in try Integer<UInt8>.Debug.fmt(byte, inner) })
            }
            return try list.finish()
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = ProcessOutput

        public static func fmt(_ value: ProcessOutput, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Output"),
                [
                    (Str("status"), DynDebug { (inner: Formatter) throws(Panic) in try ProcessExitStatus.Debug.fmt(value.status, inner) }),
                    (Str("stdout"), written(value.stdout)),
                    (Str("stderr"), written(value.stderr)),
                ])
        }
    }

    public enum PartialEq: PartialEqWitness {
        public typealias Value = ProcessOutput
        public typealias Other = ProcessOutput
        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: ProcessOutput, _ other: ProcessOutput, at location: Location) throws(Panic) -> Swift.Bool {
            value.status == other.status && value.stdout.elements == other.stdout.elements
                && value.stderr.elements == other.stderr.elements
        }
    }

    /// A clone of each field: the vectors as `to_vec` makes them, of exactly their room.
    public enum Clone: CloneWitness {
        public typealias Value = ProcessOutput

        public static func clone(_ value: ProcessOutput, at location: Location) throws(Panic) -> ProcessOutput {
            ProcessOutput(status: value.status, stdout: OsStrs.made(value.stdout.elements), stderr: OsStrs.made(value.stderr.elements))
        }
    }
}

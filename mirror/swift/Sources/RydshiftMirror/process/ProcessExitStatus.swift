/// `process::ExitStatus` as Rust's Unix library holds it: the wait status `waitpid` gives, read
/// by the macros of the system the program was built for, and shown as Rust shows it.
public struct ProcessExitStatus: Equatable, Sendable {
    let raw: Int32

    #if canImport(Darwin)
        /// Apple's systems give a continued child the stopped status, with this stop signal.
        static let continuedSignal: Int32 = 0x13
    #endif

    /// `WTERMSIG`.
    var low: Int32 { raw & 0x7f }
    /// `WEXITSTATUS`.
    var high: Int32 { (raw >> 8) & 0xff }

    /// `WSTOPSIG`, which Apple's systems do not mask.
    var stopSignal: Int32 {
        #if canImport(Darwin)
            raw >> 8
        #else
            high
        #endif
    }

    var exited: Swift.Bool { low == 0 }
    var signaled: Swift.Bool { low != 0 && low != 0x7f }

    var stopped: Swift.Bool {
        #if canImport(Darwin)
            low == 0x7f && stopSignal != Self.continuedSignal
        #else
            raw & 0xff == 0x7f
        #endif
    }

    var continued: Swift.Bool {
        #if canImport(Darwin)
            low == 0x7f && stopSignal == Self.continuedSignal
        #else
            raw == 0xffff
        #endif
    }

    /// Each signal Rust's `signal_string` names on the system the program was built for.
    #if canImport(Darwin)
        static let signals: [(Int32, Swift.String)] = [
            (1, "SIGHUP"), (2, "SIGINT"), (3, "SIGQUIT"), (4, "SIGILL"), (5, "SIGTRAP"), (6, "SIGABRT"),
            (7, "SIGEMT"), (8, "SIGFPE"), (9, "SIGKILL"), (10, "SIGBUS"), (11, "SIGSEGV"), (12, "SIGSYS"),
            (13, "SIGPIPE"), (14, "SIGALRM"), (15, "SIGTERM"), (16, "SIGURG"), (17, "SIGSTOP"),
            (18, "SIGTSTP"), (19, "SIGCONT"), (20, "SIGCHLD"), (21, "SIGTTIN"), (22, "SIGTTOU"),
            (23, "SIGIO"), (24, "SIGXCPU"), (25, "SIGXFSZ"), (26, "SIGVTALRM"), (27, "SIGPROF"),
            (28, "SIGWINCH"), (29, "SIGINFO"), (30, "SIGUSR1"), (31, "SIGUSR2"),
        ]
    #elseif arch(x86_64) || arch(i386) || arch(arm) || arch(arm64)
        static let signals: [(Int32, Swift.String)] = [
            (1, "SIGHUP"), (2, "SIGINT"), (3, "SIGQUIT"), (4, "SIGILL"), (5, "SIGTRAP"), (6, "SIGABRT"),
            (7, "SIGBUS"), (8, "SIGFPE"), (9, "SIGKILL"), (10, "SIGUSR1"), (11, "SIGSEGV"), (12, "SIGUSR2"),
            (13, "SIGPIPE"), (14, "SIGALRM"), (15, "SIGTERM"), (16, "SIGSTKFLT"), (17, "SIGCHLD"),
            (18, "SIGCONT"), (19, "SIGSTOP"), (20, "SIGTSTP"), (21, "SIGTTIN"), (22, "SIGTTOU"),
            (23, "SIGURG"), (24, "SIGXCPU"), (25, "SIGXFSZ"), (26, "SIGVTALRM"), (27, "SIGPROF"),
            (28, "SIGWINCH"), (29, "SIGIO"), (30, "SIGPWR"), (31, "SIGSYS"),
        ]
    #else
        static let signals: [(Int32, Swift.String)] = [
            (1, "SIGHUP"), (2, "SIGINT"), (3, "SIGQUIT"), (4, "SIGILL"), (5, "SIGTRAP"), (6, "SIGABRT"),
            (7, "SIGBUS"), (8, "SIGFPE"), (9, "SIGKILL"), (10, "SIGUSR1"), (11, "SIGSEGV"), (12, "SIGUSR2"),
            (13, "SIGPIPE"), (14, "SIGALRM"), (15, "SIGTERM"), (17, "SIGCHLD"),
            (18, "SIGCONT"), (19, "SIGSTOP"), (20, "SIGTSTP"), (21, "SIGTTIN"), (22, "SIGTTOU"),
            (23, "SIGURG"), (24, "SIGXCPU"), (25, "SIGXFSZ"), (26, "SIGVTALRM"), (27, "SIGPROF"),
            (28, "SIGWINCH"), (29, "SIGIO"), (30, "SIGPWR"), (31, "SIGSYS"),
        ]
    #endif

    /// `signal_string`: the name after a signal's number, or nothing for one it does not know.
    static func signalString(_ signal: Int32) -> Swift.String {
        guard let named = signals.first(where: { (number, _) in number == signal }) else { return "" }
        return " (\(named.1))"
    }

    /// The status as its `Display` writes it, which `write!` does with no padding.
    var shown: Swift.String {
        if exited { return "exit status: \(high)" }
        if signaled {
            let dumped = raw & 0x80 != 0 ? " (core dumped)" : ""
            return "signal: \(low)\(Self.signalString(low))\(dumped)"
        }
        if stopped { return "stopped (not terminated) by signal: \(stopSignal)\(Self.signalString(stopSignal))" }
        if continued { return "continued (WIFCONTINUED)" }
        return "unrecognised wait status: \(raw) 0x\(Swift.String(UInt32(bitPattern: raw), radix: 16))"
    }

    public enum Display: DisplayWitness {
        public typealias Value = ProcessExitStatus

        public static func fmt(_ value: ProcessExitStatus, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.written(value.shown)
        }
    }

    /// `ExitStatus(unix_wait_status(N))`, as the struct and the platform's each derive it.
    public enum Debug: DebugWitness {
        public typealias Value = ProcessExitStatus

        public static func fmt(_ value: ProcessExitStatus, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("ExitStatus"),
                [
                    DynDebug { (status: Formatter) throws(Panic) in
                        try Formatter.debugTuple(
                            status, Str("unix_wait_status"),
                            [DynDebug { (inner: Formatter) throws(Panic) in try Integer<Int32>.Debug.fmt(value.raw, inner) }])
                    }
                ])
        }
    }

    public typealias Clone = Copied<ProcessExitStatus>
    public typealias Copy = Copied<ProcessExitStatus>
    public typealias PartialEq = Primitive<ProcessExitStatus>

    /// `ExitStatus::default()`, a child that exited with 0.
    public enum Default: DefaultWitness {
        public typealias Value = ProcessExitStatus

        public static func `default`() throws(Panic) -> ProcessExitStatus { ProcessExitStatus(raw: 0) }
    }
}

extension Process {
    public static func exitStatusSuccess(_ status: ProcessExitStatus) -> Swift.Bool { status.raw == 0 }

    public static func exitStatusCode(_ status: ProcessExitStatus) -> Int32? { status.exited ? status.high : nil }

    public static func exitStatusSignal(_ status: ProcessExitStatus) -> Int32? { status.signaled ? status.low : nil }

    public static func exitStatusCoreDumped(_ status: ProcessExitStatus) -> Swift.Bool {
        status.signaled && status.raw & 0x80 != 0
    }

    public static func exitStatusStoppedSignal(_ status: ProcessExitStatus) -> Int32? {
        status.stopped ? status.stopSignal : nil
    }

    public static func exitStatusContinued(_ status: ProcessExitStatus) -> Swift.Bool { status.continued }

    public static func exitStatusIntoRaw(_ status: ProcessExitStatus) -> Int32 { status.raw }

    public static func exitStatusFromRaw(_ raw: Int32) -> ProcessExitStatus { ProcessExitStatus(raw: raw) }
}

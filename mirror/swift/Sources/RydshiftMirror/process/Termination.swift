/// `process::Termination` of `Value`: the `ExitCode` a value ends the process with, as `main`
/// returns it.
public protocol TerminationWitness {
    associatedtype Value
    static func report(_ value: Value) throws(Panic) -> ExitCode
}

extension Process {
    /// `Termination` of `()`: success.
    public enum TerminationUnit: TerminationWitness {
        public typealias Value = Void

        public static func report(_ value: Void) throws(Panic) -> ExitCode { .SUCCESS }
    }

    /// `Termination` of an `ExitCode`: itself.
    public enum TerminationExitCode: TerminationWitness {
        public typealias Value = ExitCode

        public static func report(_ value: ExitCode) throws(Panic) -> ExitCode { value }
    }

    /// `Termination` of `!` and `Infallible`, which no value has.
    public enum TerminationNever: TerminationWitness {
        public typealias Value = Never

        public static func report(_ value: Never) throws(Panic) -> ExitCode {}
    }

    /// `Termination` of a `Result`: what `Reporting` reports of its value, or `FAILURE` once
    /// the error is printed as `Error: {error:?}`.
    public enum TerminationResult<Held, Failure, Reporting: TerminationWitness, Shown: DebugWitness>: TerminationWitness
    where Reporting.Value == Held, Shown.Value == Failure {
        public typealias Value = RustResult<Held, Failure>

        public static func report(_ value: RustResult<Held, Failure>) throws(Panic) -> ExitCode {
            let status = try reportResult({ (held: Held) throws(Panic) in Int32(try Reporting.report(held).code) }, Shown.self)(value)
            return status == 0 ? .SUCCESS : ExitCode(code: UInt8(truncatingIfNeeded: status))
        }
    }
}

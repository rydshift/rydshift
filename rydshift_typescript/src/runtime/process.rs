//! Process entry-point names.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProcessMethod {
    Run,
    RunReporting,
    ReportUnit,
    ReportExitCode,
    ReportResult,
    /// The records of `Termination` of `()`, an `ExitCode`, `!` and a `Result`.
    TerminationUnit,
    TerminationExitCode,
    TerminationNever,
    TerminationResult,
    Exit,
    Abort,
}

impl ProcessMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::RunReporting => "runReporting",
            Self::ReportUnit => "reportUnit",
            Self::ReportExitCode => "reportExitCode",
            Self::ReportResult => "reportResult",
            Self::TerminationUnit => "TerminationUnit",
            Self::TerminationExitCode => "TerminationExitCode",
            Self::TerminationNever => "TerminationNever",
            Self::TerminationResult => "terminationResult",
            Self::Exit => "exit",
            Self::Abort => "abort",
        }
    }
}

/// A constant of the runtime's time classes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeConstant {
    Zero,
    Max,
    Second,
    Millisecond,
    Microsecond,
    Nanosecond,
    UnixEpoch,
}

impl TimeConstant {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Zero => "ZERO",
            Self::Max => "MAX",
            Self::Second => "SECOND",
            Self::Millisecond => "MILLISECOND",
            Self::Microsecond => "MICROSECOND",
            Self::Nanosecond => "NANOSECOND",
            Self::UnixEpoch => "UNIX_EPOCH",
        }
    }
}

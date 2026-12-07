//! `std::process`'s child processes as Rust's Unix library runs them: a command built up and run
//! to its end, the streams it hands the child, and the wait status and output it gives back.

/// A type of `std::process` that runs a child.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum ProcessType {
    /// `process::Command`: a program, its arguments, the changes to its environment, its
    /// directory and its streams.
    Command,
    /// `process::Stdio`: what a stream of the child is.
    Stdio,
    /// `process::ExitStatus`: the wait status the child ended with.
    ExitStatus,
    /// `process::Output`: a finished child's status and what it wrote, with public fields.
    Output,
}

impl ProcessType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "std::process::Command" => Self::Command,
            "std::process::Stdio" => Self::Stdio,
            "std::process::ExitStatus" => Self::ExitStatus,
            "std::process::Output" => Self::Output,
            _ => return None,
        })
    }
}

/// What a function views, by the `AsRef` it is bound by: operating-system text or a path.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProcessViewed {
    /// By `AsRef<OsStr>`.
    OsStr,
    /// By `AsRef<Path>`.
    Path,
}

parsed_items! {
    /// A function of `std::process` that runs a child, or a method of one of its types.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum ProcessFunction {
        CommandNew = "std::process::Command::new",
        CommandArg = "std::process::Command::arg",
        CommandArgs = "std::process::Command::args",
        CommandEnv = "std::process::Command::env",
        CommandEnvs = "std::process::Command::envs",
        CommandEnvRemove = "std::process::Command::env_remove",
        CommandEnvClear = "std::process::Command::env_clear",
        CommandCurrentDir = "std::process::Command::current_dir",
        CommandStdin = "std::process::Command::stdin",
        CommandStdout = "std::process::Command::stdout",
        CommandStderr = "std::process::Command::stderr",
        CommandStatus = "std::process::Command::status",
        CommandOutput = "std::process::Command::output",
        CommandGetProgram = "std::process::Command::get_program",
        CommandGetCurrentDir = "std::process::Command::get_current_dir",
        CommandGetEnvClear = "std::process::Command::get_env_clear",
        StdioInherit = "std::process::Stdio::inherit",
        StdioPiped = "std::process::Stdio::piped",
        StdioNull = "std::process::Stdio::null",
        ExitStatusSuccess = "std::process::ExitStatus::success",
        ExitStatusCode = "std::process::ExitStatus::code",
        ExitStatusSignal = "std::os::unix::process::ExitStatusExt::signal",
        ExitStatusCoreDumped = "std::os::unix::process::ExitStatusExt::core_dumped",
        ExitStatusStoppedSignal = "std::os::unix::process::ExitStatusExt::stopped_signal",
        ExitStatusContinued = "std::os::unix::process::ExitStatusExt::continued",
        ExitStatusIntoRaw = "std::os::unix::process::ExitStatusExt::into_raw",
        ExitStatusFromRaw = "std::os::unix::process::ExitStatusExt::from_raw",
    }
}

impl ProcessFunction {
    /// What each operand after the receiver, or from the first where there is none, is viewed
    /// as by an `AsRef` it is bound by and takes by value; empty where it views none.
    pub const fn viewed(self) -> &'static [ProcessViewed] {
        match self {
            Self::CommandNew | Self::CommandArg | Self::CommandEnvRemove => &[ProcessViewed::OsStr],
            Self::CommandEnv => &[ProcessViewed::OsStr, ProcessViewed::OsStr],
            Self::CommandCurrentDir => &[ProcessViewed::Path],
            Self::CommandArgs
            | Self::CommandEnvs
            | Self::CommandEnvClear
            | Self::CommandStdin
            | Self::CommandStdout
            | Self::CommandStderr
            | Self::CommandStatus
            | Self::CommandOutput
            | Self::CommandGetProgram
            | Self::CommandGetCurrentDir
            | Self::CommandGetEnvClear
            | Self::StdioInherit
            | Self::StdioPiped
            | Self::StdioNull
            | Self::ExitStatusSuccess
            | Self::ExitStatusCode
            | Self::ExitStatusSignal
            | Self::ExitStatusCoreDumped
            | Self::ExitStatusStoppedSignal
            | Self::ExitStatusContinued
            | Self::ExitStatusIntoRaw
            | Self::ExitStatusFromRaw => &[],
        }
    }

    /// Whether its first operand is a command it builds up, by a mutable reference.
    pub const fn has_receiver(self) -> bool {
        !matches!(
            self,
            Self::CommandNew
                | Self::StdioInherit
                | Self::StdioPiped
                | Self::StdioNull
                | Self::ExitStatusFromRaw
        ) && !self.of_status()
    }

    /// Whether it is a method of `ExitStatus`, which takes the status by reference.
    pub const fn of_status(self) -> bool {
        matches!(
            self,
            Self::ExitStatusSuccess
                | Self::ExitStatusCode
                | Self::ExitStatusSignal
                | Self::ExitStatusCoreDumped
                | Self::ExitStatusStoppedSignal
                | Self::ExitStatusContinued
                | Self::ExitStatusIntoRaw
        )
    }

    /// Whether it takes, after the command, a stream it converts into a `Stdio` by `Into`.
    pub const fn takes_stream(self) -> bool {
        matches!(
            self,
            Self::CommandStdin | Self::CommandStdout | Self::CommandStderr
        )
    }

    /// Whether it takes an iterator whose items it views: the arguments `args` adds, or the
    /// pairs of names and values `envs` sets.
    pub const fn takes_iterator(self) -> bool {
        matches!(self, Self::CommandArgs | Self::CommandEnvs)
    }

    /// Whether it takes a value it drops once it returns: text or a path it views, an iterator
    /// of them, or a stream it converts.
    pub const fn takes_values(self) -> bool {
        !self.viewed().is_empty() || self.takes_iterator() || self.takes_stream()
    }

    /// The name of the runtime's function that makes the call, the same in each back end's
    /// runtime.
    pub const fn runtime_name(self) -> &'static str {
        match self {
            Self::CommandNew => "commandNew",
            Self::CommandArg => "commandArg",
            Self::CommandArgs => "commandArgs",
            Self::CommandEnv => "commandEnv",
            Self::CommandEnvs => "commandEnvs",
            Self::CommandEnvRemove => "commandEnvRemove",
            Self::CommandEnvClear => "commandEnvClear",
            Self::CommandCurrentDir => "commandCurrentDir",
            Self::CommandStdin => "commandStdin",
            Self::CommandStdout => "commandStdout",
            Self::CommandStderr => "commandStderr",
            Self::CommandStatus => "commandStatus",
            Self::CommandOutput => "commandOutput",
            Self::CommandGetProgram => "commandGetProgram",
            Self::CommandGetCurrentDir => "commandGetCurrentDir",
            Self::CommandGetEnvClear => "commandGetEnvClear",
            Self::StdioInherit => "stdioInherit",
            Self::StdioPiped => "stdioPiped",
            Self::StdioNull => "stdioNull",
            Self::ExitStatusSuccess => "exitStatusSuccess",
            Self::ExitStatusCode => "exitStatusCode",
            Self::ExitStatusSignal => "exitStatusSignal",
            Self::ExitStatusCoreDumped => "exitStatusCoreDumped",
            Self::ExitStatusStoppedSignal => "exitStatusStoppedSignal",
            Self::ExitStatusContinued => "exitStatusContinued",
            Self::ExitStatusIntoRaw => "exitStatusIntoRaw",
            Self::ExitStatusFromRaw => "exitStatusFromRaw",
        }
    }
}

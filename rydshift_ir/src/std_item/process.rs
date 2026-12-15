//! `std::process`'s child processes as Rust's Unix library runs them: a command built up and run
//! to its end, the streams it hands the child, and the wait status and output it gives back.

use crate::std_sites::LibrarySite;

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
    /// `process::Child`: a running child, whose piped streams are public fields.
    Child,
    /// `process::ChildStdin`: the end of the pipe a child reads, which the parent writes.
    ChildStdin,
    /// `process::ChildStdout` and `process::ChildStderr`: the ends of the pipes a child writes,
    /// which the parent reads.
    ChildStdout,
    ChildStderr,
    /// `io::PipeReader` and `io::PipeWriter`: the ends of a pipe the program makes.
    PipeReader,
    PipeWriter,
    /// `os::fd::OwnedFd`: an open descriptor, which any of these and a `File` is made of and into.
    OwnedFd,
    /// `os::fd::BorrowedFd`: one lent, a copy of which lends the same.
    BorrowedFd,
}

impl ProcessType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "std::process::Command" => Self::Command,
            "std::process::Stdio" => Self::Stdio,
            "std::process::ExitStatus" => Self::ExitStatus,
            "std::process::Output" => Self::Output,
            "std::process::Child" => Self::Child,
            "std::process::ChildStdin" => Self::ChildStdin,
            "std::process::ChildStdout" => Self::ChildStdout,
            "std::process::ChildStderr" => Self::ChildStderr,
            "std::io::pipe::PipeReader" => Self::PipeReader,
            "std::io::pipe::PipeWriter" => Self::PipeWriter,
            "std::os::fd::owned::OwnedFd" => Self::OwnedFd,
            "std::os::fd::owned::BorrowedFd" => Self::BorrowedFd,
            _ => return None,
        })
    }

    /// The TypeScript runtime's function that closes the descriptors a value of it holds, as it
    /// drops: a command those of the streams it was given, a stream the one it was made of, and
    /// a child those of its pipes; none where it holds none.
    pub const fn drop_name(self) -> Option<&'static str> {
        match self {
            Self::Command => Some("dropCommand"),
            Self::Stdio => Some("dropStdio"),
            Self::Child => Some("dropChild"),
            Self::ChildStdin
            | Self::ChildStdout
            | Self::ChildStderr
            | Self::PipeReader
            | Self::PipeWriter
            | Self::OwnedFd => Some("dropDescriptor"),
            Self::ExitStatus | Self::Output | Self::BorrowedFd => None,
        }
    }

    /// Whether a value of it is an open descriptor, which each other such type is made of.
    pub const fn is_descriptor(self) -> bool {
        match self {
            Self::ChildStdin
            | Self::ChildStdout
            | Self::ChildStderr
            | Self::PipeReader
            | Self::PipeWriter
            | Self::OwnedFd
            | Self::BorrowedFd => true,
            Self::Command | Self::Stdio | Self::ExitStatus | Self::Output | Self::Child => false,
        }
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
    /// A function of `std::process` that runs a child, or a method of one of its types, and a
    /// function of a descriptor: `io::pipe`, a clone of one, `borrow_raw` and `fchown`.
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
        CommandSpawn = "std::process::Command::spawn",
        CommandGetProgram = "std::process::Command::get_program",
        CommandGetCurrentDir = "std::process::Command::get_current_dir",
        CommandGetEnvClear = "std::process::Command::get_env_clear",
        CommandExec = "std::os::unix::process::CommandExt::exec",
        CommandArg0 = "std::os::unix::process::CommandExt::arg0",
        CommandUid = "std::os::unix::process::CommandExt::uid",
        CommandGid = "std::os::unix::process::CommandExt::gid",
        CommandProcessGroup = "std::os::unix::process::CommandExt::process_group",
        CommandGroups = "std::os::unix::process::CommandExt::groups",
        CommandPreExec = "std::os::unix::process::CommandExt::pre_exec",
        CommandChroot = "std::os::unix::process::CommandExt::chroot",
        CommandSetsid = "std::os::unix::process::CommandExt::setsid",
        CommandGetArgs = "std::process::Command::get_args",
        CommandGetEnvs = "std::process::Command::get_envs",
        Pipe = "std::io::pipe::pipe",
        PipeReaderTryClone = "std::io::pipe::PipeReader::try_clone",
        PipeWriterTryClone = "std::io::pipe::PipeWriter::try_clone",
        OwnedFdTryClone = "std::os::fd::owned::OwnedFd::try_clone",
        BorrowedFdTryCloneToOwned = "std::os::fd::owned::BorrowedFd::try_clone_to_owned",
        BorrowedFdBorrowRaw = "std::os::fd::owned::BorrowedFd::borrow_raw",
        Fchown = "std::os::unix::fs::fchown",
        StdioInherit = "std::process::Stdio::inherit",
        StdioPiped = "std::process::Stdio::piped",
        StdioNull = "std::process::Stdio::null",
        ChildId = "std::process::Child::id",
        ChildKill = "std::process::Child::kill",
        ChildSendSignal = "std::os::unix::process::ChildExt::send_signal",
        ChildSendProcessGroupSignal = "std::os::unix::process::ChildExt::send_process_group_signal",
        ChildKillProcessGroup = "std::os::unix::process::ChildExt::kill_process_group",
        ChildWait = "std::process::Child::wait",
        ChildTryWait = "std::process::Child::try_wait",
        ChildWaitWithOutput = "std::process::Child::wait_with_output",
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
            Self::CommandNew | Self::CommandArg | Self::CommandEnvRemove | Self::CommandArg0 => {
                &[ProcessViewed::OsStr]
            }
            Self::CommandEnv => &[ProcessViewed::OsStr, ProcessViewed::OsStr],
            Self::CommandCurrentDir | Self::CommandChroot => &[ProcessViewed::Path],
            Self::CommandArgs
            | Self::CommandEnvs
            | Self::CommandEnvClear
            | Self::CommandStdin
            | Self::CommandStdout
            | Self::CommandStderr
            | Self::CommandStatus
            | Self::CommandOutput
            | Self::CommandSpawn
            | Self::CommandGetProgram
            | Self::CommandGetCurrentDir
            | Self::CommandGetEnvClear
            | Self::CommandExec
            | Self::CommandUid
            | Self::CommandGid
            | Self::CommandProcessGroup
            | Self::CommandGroups
            | Self::CommandPreExec
            | Self::CommandSetsid
            | Self::ChildSendSignal
            | Self::ChildSendProcessGroupSignal
            | Self::ChildKillProcessGroup
            | Self::CommandGetArgs
            | Self::CommandGetEnvs
            | Self::Pipe
            | Self::PipeReaderTryClone
            | Self::PipeWriterTryClone
            | Self::OwnedFdTryClone
            | Self::BorrowedFdTryCloneToOwned
            | Self::BorrowedFdBorrowRaw
            | Self::Fchown
            | Self::ChildId
            | Self::ChildKill
            | Self::ChildWait
            | Self::ChildTryWait
            | Self::ChildWaitWithOutput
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

    /// Whether its first operand is a command it builds up or a child it asks of, which it views
    /// by no `AsRef`.
    pub const fn has_receiver(self) -> bool {
        !matches!(
            self,
            Self::CommandNew
                | Self::Pipe
                | Self::BorrowedFdBorrowRaw
                | Self::Fchown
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
    pub fn takes_stream(self) -> bool {
        self.stream_site().is_some()
    }

    /// Where a function that takes a stream calls the stream's `into`, which tracks its caller.
    pub fn stream_site(self) -> Option<LibrarySite> {
        [
            (Self::CommandStdin, LibrarySite::CommandStdinInto),
            (Self::CommandStdout, LibrarySite::CommandStdoutInto),
            (Self::CommandStderr, LibrarySite::CommandStderrInto),
        ]
        .into_iter()
        .find_map(|(taking, site)| (taking == self).then_some(site))
    }

    /// Whether it sets what the child does before its program runs, which only a process that
    /// starts the child itself, by a fork, can set: code run in it, its supplementary groups,
    /// process group and root directory.
    pub const fn sets_up_child(self) -> bool {
        matches!(
            self,
            Self::CommandProcessGroup
                | Self::CommandGroups
                | Self::CommandPreExec
                | Self::CommandChroot
        )
    }

    /// Whether it takes an iterator whose items it views: the arguments `args` adds, or the
    /// pairs of names and values `envs` sets.
    pub const fn takes_iterator(self) -> bool {
        matches!(self, Self::CommandArgs | Self::CommandEnvs)
    }

    /// Whether it takes a value it drops once it returns: text or a path it views, an iterator of
    /// them, or what holds the descriptor `fchown` borrows. The stream a command takes it keeps.
    pub const fn takes_values(self) -> bool {
        !self.viewed().is_empty() || self.takes_iterator() || matches!(self, Self::Fchown)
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
            Self::CommandSpawn => "commandSpawn",
            Self::CommandGetProgram => "commandGetProgram",
            Self::CommandGetCurrentDir => "commandGetCurrentDir",
            Self::CommandGetEnvClear => "commandGetEnvClear",
            Self::CommandExec => "commandExec",
            Self::CommandArg0 => "commandArg0",
            Self::CommandUid => "commandUid",
            Self::CommandGid => "commandGid",
            Self::CommandProcessGroup => "commandProcessGroup",
            Self::CommandGroups => "commandGroups",
            Self::CommandPreExec => "commandPreExec",
            Self::CommandChroot => "commandChroot",
            Self::CommandSetsid => "commandSetsid",
            Self::ChildSendSignal => "childSendSignal",
            Self::ChildSendProcessGroupSignal => "childSendProcessGroupSignal",
            Self::ChildKillProcessGroup => "childKillProcessGroup",
            Self::CommandGetArgs => "commandGetArgs",
            Self::CommandGetEnvs => "commandGetEnvs",
            Self::Pipe => "pipe",
            Self::PipeReaderTryClone
            | Self::PipeWriterTryClone
            | Self::OwnedFdTryClone
            | Self::BorrowedFdTryCloneToOwned => "descriptorTryClone",
            Self::BorrowedFdBorrowRaw => "descriptorBorrowRaw",
            Self::Fchown => "fchown",
            Self::StdioInherit => "stdioInherit",
            Self::StdioPiped => "stdioPiped",
            Self::StdioNull => "stdioNull",
            Self::ChildId => "childId",
            Self::ChildKill => "childKill",
            Self::ChildWait => "childWait",
            Self::ChildTryWait => "childTryWait",
            Self::ChildWaitWithOutput => "childWaitWithOutput",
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

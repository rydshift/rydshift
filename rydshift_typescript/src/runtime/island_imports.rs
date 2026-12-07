//! What the runtime gives an island: the system interface, the program's errors and the host's
//! errors of the operating system, the program's values it holds as proxies, and what a threaded
//! one starts threads and shares memory by.

use crate::island::wasm::HostImport;

/// The module an island takes its system interface from.
const WASI_MODULE: &str = "wasi_snapshot_preview1";

/// A function of the system interface the runtime gives an island.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WasiFunction {
    /// The program's arguments, which `std::env::args` reads.
    ArgsGet,
    ArgsSizesGet,
    ClockTimeGet,
    EnvironGet,
    EnvironSizesGet,
    FdClose,
    /// What a descriptor is, which `IsTerminal` asks of a standard stream.
    FdFdstatGet,
    FdFilestatGet,
    FdPrestatDirName,
    FdPrestatGet,
    /// Standard input, through the program's buffer of it.
    FdRead,
    FdReaddir,
    FdSeek,
    FdWrite,
    /// What `std::fs` asks of a path, in a directory the island has none of.
    PathCreateDirectory,
    PathFilestatGet,
    PathOpen,
    PathRemoveDirectory,
    PathRename,
    PathUnlinkFile,
    /// Waiting for a time, which is how a thread sleeps.
    PollOneoff,
    ProcExit,
    /// Random bytes, which the standard library keys a `HashMap` with and getrandom reads.
    RandomGet,
    SchedYield,
}

impl WasiFunction {
    pub const ALL: [Self; 24] = [
        Self::ArgsGet,
        Self::ArgsSizesGet,
        Self::ClockTimeGet,
        Self::EnvironGet,
        Self::EnvironSizesGet,
        Self::FdClose,
        Self::FdFdstatGet,
        Self::FdFilestatGet,
        Self::FdPrestatDirName,
        Self::FdPrestatGet,
        Self::FdRead,
        Self::FdReaddir,
        Self::FdSeek,
        Self::FdWrite,
        Self::PathCreateDirectory,
        Self::PathFilestatGet,
        Self::PathOpen,
        Self::PathRemoveDirectory,
        Self::PathRename,
        Self::PathUnlinkFile,
        Self::PollOneoff,
        Self::ProcExit,
        Self::RandomGet,
        Self::SchedYield,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ArgsGet => "args_get",
            Self::ArgsSizesGet => "args_sizes_get",
            Self::ClockTimeGet => "clock_time_get",
            Self::EnvironGet => "environ_get",
            Self::EnvironSizesGet => "environ_sizes_get",
            Self::FdClose => "fd_close",
            Self::FdFdstatGet => "fd_fdstat_get",
            Self::FdFilestatGet => "fd_filestat_get",
            Self::FdPrestatDirName => "fd_prestat_dir_name",
            Self::FdPrestatGet => "fd_prestat_get",
            Self::FdRead => "fd_read",
            Self::FdReaddir => "fd_readdir",
            Self::FdSeek => "fd_seek",
            Self::FdWrite => "fd_write",
            Self::PathCreateDirectory => "path_create_directory",
            Self::PathFilestatGet => "path_filestat_get",
            Self::PathOpen => "path_open",
            Self::PathRemoveDirectory => "path_remove_directory",
            Self::PathRename => "path_rename",
            Self::PathUnlinkFile => "path_unlink_file",
            Self::PollOneoff => "poll_oneoff",
            Self::ProcExit => "proc_exit",
            Self::RandomGet => "random_get",
            Self::SchedYield => "sched_yield",
        }
    }
}

/// The module an island reaches the program's errors, the host's errors of the operating system
/// and the program's values it holds as proxies through.
const ERROR_MODULE: &str = "rydshift";

/// A function of the module `rydshift`: the island's support reaches an error of the program's
/// through the first six, asks whether the program holds a payload of a type of its crate as its
/// value through the seventh, and its standard library numbers, kinds and words an error of the
/// operating system as the host does through the rest (`host-errors.ts`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrorFunction {
    ErrorFormat,
    ErrorText,
    ErrorSource,
    ErrorDescription,
    ErrorCause,
    ErrorRelease,
    PayloadKnown,
    OsCode,
    OsKind,
    OsText,
}

impl ErrorFunction {
    pub const ALL: [Self; 10] = [
        Self::ErrorFormat,
        Self::ErrorText,
        Self::ErrorSource,
        Self::ErrorDescription,
        Self::ErrorCause,
        Self::ErrorRelease,
        Self::PayloadKnown,
        Self::OsCode,
        Self::OsKind,
        Self::OsText,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ErrorFormat => "error_format",
            Self::ErrorText => "error_text",
            Self::ErrorSource => "error_source",
            Self::ErrorDescription => "error_description",
            Self::ErrorCause => "error_cause",
            Self::ErrorRelease => "error_release",
            Self::PayloadKnown => "payload_known",
            Self::OsCode => "os_code",
            Self::OsKind => "os_kind",
            Self::OsText => "os_text",
        }
    }
}

/// A function of the module `rydshift` an island reaches a value of the program's through,
/// which it holds as a proxy: calls a method of it, reads the answer, lets go of it, moves it
/// to another call's slot, keeps a slot past its call, and points a slot at another's
/// (`proxies.ts`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProxyFunction {
    Call,
    Answer,
    Release,
    Rehome,
    Retain,
    Alias,
}

impl ProxyFunction {
    pub const ALL: [Self; 6] = [
        Self::Call,
        Self::Answer,
        Self::Release,
        Self::Rehome,
        Self::Retain,
        Self::Alias,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Call => "proxy_call",
            Self::Answer => "proxy_answer",
            Self::Release => "proxy_release",
            Self::Rehome => "proxy_rehome",
            Self::Retain => "proxy_retain",
            Self::Alias => "proxy_alias",
        }
    }
}

/// What the runtime gives an island compiled for threads, beside the system interface.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThreadImport {
    /// The memory every thread of the island shares, which is made for it.
    Memory,
    /// `wasi-threads`' start of a thread, as a worker.
    Spawn,
}

impl ThreadImport {
    pub const ALL: [Self; 2] = [Self::Memory, Self::Spawn];

    pub const fn module(self) -> &'static str {
        match self {
            Self::Memory => "env",
            Self::Spawn => "wasi",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Memory => "memory",
            Self::Spawn => "thread-spawn",
        }
    }
}

/// Everything the runtime gives an island that asks for it.
pub fn host_imports() -> Vec<HostImport> {
    WasiFunction::ALL
        .iter()
        .map(|function| HostImport {
            module: WASI_MODULE.to_owned(),
            name: function.as_str().to_owned(),
        })
        .chain(ErrorFunction::ALL.iter().map(|function| HostImport {
            module: ERROR_MODULE.to_owned(),
            name: function.as_str().to_owned(),
        }))
        .chain(ProxyFunction::ALL.iter().map(|function| HostImport {
            module: ERROR_MODULE.to_owned(),
            name: function.as_str().to_owned(),
        }))
        .chain(ThreadImport::ALL.iter().map(|import| HostImport {
            module: import.module().to_owned(),
            name: import.as_str().to_owned(),
        }))
        .collect()
}

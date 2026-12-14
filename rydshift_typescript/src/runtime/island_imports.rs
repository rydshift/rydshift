//! What the runtime gives an island: the system interface, its sockets, pipes and children, the
//! program's errors and the host's errors of the operating system, the program's values it holds
//! as proxies, and what a threaded one starts threads and shares memory by.

use crate::island::wasm::HostImport;

/// The module an island takes its system interface from.
const WASI_MODULE: &str = "wasi_snapshot_preview1";

/// A function of the system interface the runtime gives an island: all of WASI's first version,
/// whose descriptors are the host's files, directories, sockets and pipes (`system/`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WasiFunction {
    ArgsGet,
    ArgsSizesGet,
    ClockResGet,
    ClockTimeGet,
    EnvironGet,
    EnvironSizesGet,
    FdAdvise,
    FdAllocate,
    FdClose,
    FdDatasync,
    FdFdstatGet,
    FdFdstatSetFlags,
    FdFdstatSetRights,
    FdFilestatGet,
    FdFilestatSetSize,
    FdFilestatSetTimes,
    FdPread,
    FdPrestatDirName,
    FdPrestatGet,
    FdPwrite,
    FdRead,
    FdReaddir,
    FdRenumber,
    FdSeek,
    FdSync,
    FdTell,
    FdWrite,
    PathCreateDirectory,
    PathFilestatGet,
    PathFilestatSetTimes,
    PathLink,
    PathOpen,
    PathReadlink,
    PathRemoveDirectory,
    PathRename,
    PathSymlink,
    PathUnlinkFile,
    PollOneoff,
    ProcExit,
    ProcRaise,
    RandomGet,
    SchedYield,
    SockAccept,
    SockRecv,
    SockSend,
    SockShutdown,
}

impl WasiFunction {
    pub const ALL: [Self; 46] = [
        Self::ArgsGet,
        Self::ArgsSizesGet,
        Self::ClockResGet,
        Self::ClockTimeGet,
        Self::EnvironGet,
        Self::EnvironSizesGet,
        Self::FdAdvise,
        Self::FdAllocate,
        Self::FdClose,
        Self::FdDatasync,
        Self::FdFdstatGet,
        Self::FdFdstatSetFlags,
        Self::FdFdstatSetRights,
        Self::FdFilestatGet,
        Self::FdFilestatSetSize,
        Self::FdFilestatSetTimes,
        Self::FdPread,
        Self::FdPrestatDirName,
        Self::FdPrestatGet,
        Self::FdPwrite,
        Self::FdRead,
        Self::FdReaddir,
        Self::FdRenumber,
        Self::FdSeek,
        Self::FdSync,
        Self::FdTell,
        Self::FdWrite,
        Self::PathCreateDirectory,
        Self::PathFilestatGet,
        Self::PathFilestatSetTimes,
        Self::PathLink,
        Self::PathOpen,
        Self::PathReadlink,
        Self::PathRemoveDirectory,
        Self::PathRename,
        Self::PathSymlink,
        Self::PathUnlinkFile,
        Self::PollOneoff,
        Self::ProcExit,
        Self::ProcRaise,
        Self::RandomGet,
        Self::SchedYield,
        Self::SockAccept,
        Self::SockRecv,
        Self::SockSend,
        Self::SockShutdown,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ArgsGet => "args_get",
            Self::ArgsSizesGet => "args_sizes_get",
            Self::ClockResGet => "clock_res_get",
            Self::ClockTimeGet => "clock_time_get",
            Self::EnvironGet => "environ_get",
            Self::EnvironSizesGet => "environ_sizes_get",
            Self::FdAdvise => "fd_advise",
            Self::FdAllocate => "fd_allocate",
            Self::FdClose => "fd_close",
            Self::FdDatasync => "fd_datasync",
            Self::FdFdstatGet => "fd_fdstat_get",
            Self::FdFdstatSetFlags => "fd_fdstat_set_flags",
            Self::FdFdstatSetRights => "fd_fdstat_set_rights",
            Self::FdFilestatGet => "fd_filestat_get",
            Self::FdFilestatSetSize => "fd_filestat_set_size",
            Self::FdFilestatSetTimes => "fd_filestat_set_times",
            Self::FdPread => "fd_pread",
            Self::FdPrestatDirName => "fd_prestat_dir_name",
            Self::FdPrestatGet => "fd_prestat_get",
            Self::FdPwrite => "fd_pwrite",
            Self::FdRead => "fd_read",
            Self::FdReaddir => "fd_readdir",
            Self::FdRenumber => "fd_renumber",
            Self::FdSeek => "fd_seek",
            Self::FdSync => "fd_sync",
            Self::FdTell => "fd_tell",
            Self::FdWrite => "fd_write",
            Self::PathCreateDirectory => "path_create_directory",
            Self::PathFilestatGet => "path_filestat_get",
            Self::PathFilestatSetTimes => "path_filestat_set_times",
            Self::PathLink => "path_link",
            Self::PathOpen => "path_open",
            Self::PathReadlink => "path_readlink",
            Self::PathRemoveDirectory => "path_remove_directory",
            Self::PathRename => "path_rename",
            Self::PathSymlink => "path_symlink",
            Self::PathUnlinkFile => "path_unlink_file",
            Self::PollOneoff => "poll_oneoff",
            Self::ProcExit => "proc_exit",
            Self::ProcRaise => "proc_raise",
            Self::RandomGet => "random_get",
            Self::SchedYield => "sched_yield",
            Self::SockAccept => "sock_accept",
            Self::SockRecv => "sock_recv",
            Self::SockSend => "sock_send",
            Self::SockShutdown => "sock_shutdown",
        }
    }
}

/// The module an island reaches its host's sockets, socket pairs and pipes through, which WASI's
/// first version has no calls to make (`sockets.c` of the driver's C library).
const SOCKET_MODULE: &str = "rydshift_sockets";

/// A function of the module `rydshift_sockets`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SocketFunction {
    Open,
    Connect,
    Bind,
    Listen,
    Accept,
    LocalAddress,
    PeerAddress,
    Send,
    Receive,
    Shutdown,
    GetOption,
    SetOption,
    Resolve,
    ResolveMessage,
    Pipe,
    Pair,
}

impl SocketFunction {
    pub const ALL: [Self; 16] = [
        Self::Open,
        Self::Connect,
        Self::Bind,
        Self::Listen,
        Self::Accept,
        Self::LocalAddress,
        Self::PeerAddress,
        Self::Send,
        Self::Receive,
        Self::Shutdown,
        Self::GetOption,
        Self::SetOption,
        Self::Resolve,
        Self::ResolveMessage,
        Self::Pipe,
        Self::Pair,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Connect => "connect",
            Self::Bind => "bind",
            Self::Listen => "listen",
            Self::Accept => "accept",
            Self::LocalAddress => "local_address",
            Self::PeerAddress => "peer_address",
            Self::Send => "send",
            Self::Receive => "receive",
            Self::Shutdown => "shutdown",
            Self::GetOption => "get_option",
            Self::SetOption => "set_option",
            Self::Resolve => "resolve",
            Self::ResolveMessage => "resolve_message",
            Self::Pipe => "pipe",
            Self::Pair => "pair",
        }
    }
}

/// The module an island's standard library starts, waits on and signals children through, and
/// reads the process's ids and the layout of a wait status by (`process-imports.ts`).
const PROCESS_MODULE: &str = "rydshift_process";

/// A function of the module `rydshift_process`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProcessFunction {
    Spawn,
    Wait,
    Signal,
    ProcessId,
    ParentId,
    WaitLayout,
    SignalName,
}

impl ProcessFunction {
    pub const ALL: [Self; 7] = [
        Self::Spawn,
        Self::Wait,
        Self::Signal,
        Self::ProcessId,
        Self::ParentId,
        Self::WaitLayout,
        Self::SignalName,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Spawn => "spawn",
            Self::Wait => "wait",
            Self::Signal => "signal",
            Self::ProcessId => "process_id",
            Self::ParentId => "parent_id",
            Self::WaitLayout => "wait_layout",
            Self::SignalName => "signal_name",
        }
    }
}

/// The module an island reaches the program's errors, the host's errors of the operating system
/// and the program's values it holds as proxies through.
const ERROR_MODULE: &str = "rydshift";

/// A function of the module `rydshift`: the island's support reaches an error of the program's
/// through the first six, asks whether the program holds a payload of a type of its crate as its
/// value through the seventh, its standard library numbers, kinds and words an error of the
/// operating system as the host does through the next three (`host-errors.ts`), and its C
/// library and standard library read and change the process's working directory, change a file's
/// mode and owner, give the mode a file is created with, read the rest of a file's status, find
/// the account's home directory and the program's file, duplicate a descriptor and move the
/// calling thread's scheduling priority through the last ten.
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
    OsErrno,
    OsKind,
    OsText,
    CurrentDirectory,
    ChangeDirectory,
    ChangeMode,
    ChangeOwner,
    Lock,
    CreationMode,
    StatRest,
    HomeDirectory,
    CurrentProgram,
    HostName,
    Processors,
    Duplicate,
    Nice,
}

impl ErrorFunction {
    pub const ALL: [Self; 24] = [
        Self::ErrorFormat,
        Self::ErrorText,
        Self::ErrorSource,
        Self::ErrorDescription,
        Self::ErrorCause,
        Self::ErrorRelease,
        Self::PayloadKnown,
        Self::OsCode,
        Self::OsErrno,
        Self::OsKind,
        Self::OsText,
        Self::CurrentDirectory,
        Self::ChangeDirectory,
        Self::ChangeMode,
        Self::ChangeOwner,
        Self::Lock,
        Self::CreationMode,
        Self::StatRest,
        Self::HomeDirectory,
        Self::CurrentProgram,
        Self::HostName,
        Self::Processors,
        Self::Duplicate,
        Self::Nice,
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
            Self::OsErrno => "os_errno",
            Self::OsKind => "os_kind",
            Self::OsText => "os_text",
            Self::CurrentDirectory => "current_directory",
            Self::ChangeDirectory => "change_directory",
            Self::ChangeMode => "change_mode",
            Self::ChangeOwner => "change_owner",
            Self::Lock => "lock",
            Self::CreationMode => "creation_mode",
            Self::StatRest => "stat_rest",
            Self::HomeDirectory => "home_directory",
            Self::CurrentProgram => "current_program",
            Self::HostName => "host_name",
            Self::Processors => "processors",
            Self::Duplicate => "duplicate",
            Self::Nice => "nice",
        }
    }
}

/// A function of the module `rydshift` an island reaches a value of the program's through,
/// which it holds as a proxy: calls a method of it, reads the answer and
/// what it left of what it was lent to change, lets go of it, moves it
/// to another call's slot, copies it, puts it in a place the program lent, keeps a slot past its
/// call, and points a slot at another's (`proxies.ts`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProxyFunction {
    Call,
    Answer,
    Left,
    Release,
    Rehome,
    Copy,
    Put,
    Retain,
    Alias,
}

impl ProxyFunction {
    pub const ALL: [Self; 9] = [
        Self::Call,
        Self::Answer,
        Self::Left,
        Self::Release,
        Self::Rehome,
        Self::Copy,
        Self::Put,
        Self::Retain,
        Self::Alias,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Call => "proxy_call",
            Self::Answer => "proxy_answer",
            Self::Left => "proxy_left",
            Self::Release => "proxy_release",
            Self::Rehome => "proxy_rehome",
            Self::Copy => "proxy_copy",
            Self::Put => "proxy_put",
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
        .chain(SocketFunction::ALL.iter().map(|function| HostImport {
            module: SOCKET_MODULE.to_owned(),
            name: function.as_str().to_owned(),
        }))
        .chain(ProcessFunction::ALL.iter().map(|function| HostImport {
            module: PROCESS_MODULE.to_owned(),
            name: function.as_str().to_owned(),
        }))
        .chain(ThreadImport::ALL.iter().map(|import| HostImport {
            module: import.module().to_owned(),
            name: import.as_str().to_owned(),
        }))
        .collect()
}

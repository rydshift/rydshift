//! What the runtime gives an island: the system interface, and what a threaded one starts threads
//! and shares memory by.

use crate::island::wasm::HostImport;

/// The module an island takes its system interface from.
const WASI_MODULE: &str = "wasi_snapshot_preview1";

/// A function of the system interface the runtime gives an island.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WasiFunction {
    ClockTimeGet,
    EnvironGet,
    EnvironSizesGet,
    FdClose,
    FdPrestatDirName,
    FdPrestatGet,
    FdSeek,
    FdWrite,
    /// Waiting for a time, which is how a thread sleeps.
    PollOneoff,
    ProcExit,
    SchedYield,
}

impl WasiFunction {
    pub const ALL: [Self; 11] = [
        Self::ClockTimeGet,
        Self::EnvironGet,
        Self::EnvironSizesGet,
        Self::FdClose,
        Self::FdPrestatDirName,
        Self::FdPrestatGet,
        Self::FdSeek,
        Self::FdWrite,
        Self::PollOneoff,
        Self::ProcExit,
        Self::SchedYield,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClockTimeGet => "clock_time_get",
            Self::EnvironGet => "environ_get",
            Self::EnvironSizesGet => "environ_sizes_get",
            Self::FdClose => "fd_close",
            Self::FdPrestatDirName => "fd_prestat_dir_name",
            Self::FdPrestatGet => "fd_prestat_get",
            Self::FdSeek => "fd_seek",
            Self::FdWrite => "fd_write",
            Self::PollOneoff => "poll_oneoff",
            Self::ProcExit => "proc_exit",
            Self::SchedYield => "sched_yield",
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
        .chain(ThreadImport::ALL.iter().map(|import| HostImport {
            module: import.module().to_owned(),
            name: import.as_str().to_owned(),
        }))
        .collect()
}

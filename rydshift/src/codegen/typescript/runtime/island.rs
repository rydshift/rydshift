//! The members of the runtime's `Island` namespace, and what the runtime gives an island.

use crate::codegen::traits::HostImport;
use crate::ir::island::Scalar;
use crate::ir::types::{FloatType, IntType};

/// The name the module that loads a crate's island exports it under.
pub const ISLAND_BINDING: &str = "island";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IslandMember {
    Call,
    Load,
}

impl IslandMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Call => "call",
            Self::Load => "load",
        }
    }
}

/// The module an island for `wasm32-wasip1` takes its host from.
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
    ProcExit,
}

impl WasiFunction {
    pub const ALL: [Self; 9] = [
        Self::ClockTimeGet,
        Self::EnvironGet,
        Self::EnvironSizesGet,
        Self::FdClose,
        Self::FdPrestatDirName,
        Self::FdPrestatGet,
        Self::FdSeek,
        Self::FdWrite,
        Self::ProcExit,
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
            Self::ProcExit => "proc_exit",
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
        .collect()
}

/// The two halves of a codec: what hands a value to an island, and what reads its answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CodecMethod {
    Lower,
    Lift,
}

impl CodecMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lower => "lower",
            Self::Lift => "lift",
        }
    }
}

/// The codec of a scalar in the namespace. A value as wide as a pointer has none: it is not
/// the same value in a WebAssembly island as in the program, and neither is one of 128 bits
/// a single value there.
pub const fn codec(scalar: Scalar) -> Option<&'static str> {
    Some(match scalar {
        Scalar::Bool => "bool",
        Scalar::Char => "char",
        Scalar::Int(IntType::I8) => "i8",
        Scalar::Int(IntType::I16) => "i16",
        Scalar::Int(IntType::I32) => "i32",
        Scalar::Int(IntType::I64) => "i64",
        Scalar::Int(IntType::U8) => "u8",
        Scalar::Int(IntType::U16) => "u16",
        Scalar::Int(IntType::U32) => "u32",
        Scalar::Int(IntType::U64) => "u64",
        Scalar::Float(FloatType::F32) => "f32",
        Scalar::Float(FloatType::F64) => "f64",
        Scalar::Int(IntType::I128 | IntType::U128 | IntType::Isize | IntType::Usize) => {
            return None;
        }
    })
}

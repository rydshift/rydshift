//! The standard library's item a definition path names.

use super::any::AnyFunction;
use super::atomic::AtomicFunction;
use super::c_str::CStrFunction;
use super::cell::CellFunction;
use super::char::CharFunction;
use super::clone::CloneFunction;
use super::cmp::CmpFunction;
use super::collection::CollectionFunction;
use super::collection_method::CollectionCall;
use super::duration::DurationFunction;
use super::env::EnvFunction;
use super::fmt::FmtFunction;
use super::fs::FsFunction;
use super::future::FutureFunction;
use super::hint::HintFunction;
use super::io::IoFunction;
use super::item::StdItem;
use super::iter::IterFunction;
use super::layout::LayoutFunction;
use super::library::LibraryFunction;
use super::mem::MemFunction;
use super::net::NetFunction;
use super::num::NumFunction;
use super::once::OnceFunction;
use super::ops::OpsFunction;
use super::option_result::OptionResultFunction;
use super::panic::PanicFunction;
use super::path::PathFunction;
use super::proc_macro::ProcMacroFunction;
use super::process::ProcessFunction;
use super::range::RangeFunction;
use super::slice::SliceFunction;
use super::slice_runs::SliceRunsFunction;
use super::string::StringFunction;
use super::sync::SyncFunction;
use super::sync_once::SyncOnceFunction;
use super::thread::ThreadFunction;
use super::unwind::UnwindFunction;
use super::vec::VecFunction;

impl StdItem {
    /// The item a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        AnyFunction::parse(path)
            .map(Self::Any)
            .or_else(|| CellFunction::parse(path).map(Self::Cell))
            .or_else(|| CharFunction::parse(path).map(Self::Char))
            .or_else(|| {
                FmtFunction::parse(path)
                    .map(Self::Fmt)
                    .or_else(|| CloneFunction::parse(path).map(Self::Clone))
                    .or_else(|| CollectionFunction::parse(path).map(Self::Collection))
                    .or_else(|| CmpFunction::parse(path).map(Self::Cmp))
                    .or_else(|| DurationFunction::parse(path).map(Self::Duration))
                    .or_else(|| FutureFunction::parse(path).map(Self::Future))
                    .or_else(|| HintFunction::parse(path).map(Self::Hint))
                    .or_else(|| StringFunction::parse(path).map(Self::String))
                    .or_else(|| VecFunction::parse(path).map(Self::Vec))
                    .or_else(|| IterFunction::parse(path).map(Self::Iter))
                    .or_else(|| IoFunction::parse(path).map(Self::Io))
                    .or_else(|| LayoutFunction::parse(path).map(Self::Layout))
                    .or_else(|| MemFunction::parse(path).map(Self::Mem))
                    .or_else(|| NetFunction::parse(path).map(Self::Net))
                    .or_else(|| NumFunction::parse(path).map(Self::Num))
                    .or_else(|| OptionResultFunction::parse(path).map(Self::OptionResult))
                    .or_else(|| OpsFunction::parse(path).map(Self::Ops))
                    .or_else(|| PanicFunction::parse(path).map(Self::Panic))
                    .or_else(|| PathFunction::parse(path).map(Self::Path))
                    .or_else(|| CStrFunction::parse(path).map(Self::CStr))
                    .or_else(|| EnvFunction::parse(path).map(Self::Env))
                    .or_else(|| FsFunction::parse(path).map(Self::Fs))
                    .or_else(|| ProcessFunction::parse(path).map(Self::Process))
                    .or_else(|| ProcMacroFunction::parse(path).map(Self::ProcMacro))
                    .or_else(|| RangeFunction::parse(path).map(Self::Range))
                    .or_else(|| OnceFunction::parse(path).map(Self::Once))
                    .or_else(|| SliceFunction::parse(path).map(Self::Slice))
                    .or_else(|| SliceRunsFunction::parse(path).map(Self::SliceRuns))
                    .or_else(|| LibraryFunction::parse(path).map(Self::Library))
                    .or_else(|| CollectionCall::parse(path).map(Self::CollectionMethod))
                    .or_else(|| ThreadFunction::parse(path).map(Self::Thread))
                    .or_else(|| SyncFunction::parse(path).map(Self::Sync))
                    .or_else(|| SyncOnceFunction::parse(path).map(Self::SyncOnce))
                    .or_else(|| AtomicFunction::parse(path).map(Self::Atomic))
                    .or_else(|| UnwindFunction::parse(path).map(Self::Unwind))
            })
    }
}

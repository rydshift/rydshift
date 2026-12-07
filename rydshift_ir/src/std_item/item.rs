//! A function, method or constructor of the standard library, by the family it is of.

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

/// A function, method or constructor of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StdItem {
    Any(AnyFunction),
    Cell(CellFunction),
    Char(CharFunction),
    Clone(CloneFunction),
    Collection(CollectionFunction),
    Cmp(CmpFunction),
    Duration(DurationFunction),
    Fmt(FmtFunction),
    Future(FutureFunction),
    Hint(HintFunction),
    Iter(IterFunction),
    Io(IoFunction),
    Layout(LayoutFunction),
    Mem(MemFunction),
    Net(NetFunction),
    Num(NumFunction),
    OptionResult(OptionResultFunction),
    Ops(OpsFunction),
    Panic(PanicFunction),
    Path(PathFunction),
    CStr(CStrFunction),
    Env(EnvFunction),
    Fs(FsFunction),
    Process(ProcessFunction),
    ProcMacro(ProcMacroFunction),
    Range(RangeFunction),
    Once(OnceFunction),
    Slice(SliceFunction),
    SliceRuns(SliceRunsFunction),
    String(StringFunction),
    Vec(VecFunction),
    Library(LibraryFunction),
    CollectionMethod(CollectionCall),
    Thread(ThreadFunction),
    Sync(SyncFunction),
    SyncOnce(SyncOnceFunction),
    Atomic(AtomicFunction),
    Unwind(UnwindFunction),
}

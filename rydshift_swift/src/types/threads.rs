//! The types of threads, of what they wait on and hand each other, of the panic hook, and the
//! `io::Error` a thread's builder may give: each the runtime's, generic at no more than what it
//! holds.

use rydshift_ir::std_item::StdType;

use crate::runtime::Runtime;

/// The runtime's type of `std_type`, where it is a type of threads.
pub(crate) fn threaded(std_type: StdType) -> Option<Runtime> {
    [
        (StdType::JoinHandle, Runtime::JoinHandle),
        (StdType::ScopedJoinHandle, Runtime::ScopedJoinHandle),
        (StdType::ThreadScope, Runtime::ThreadScope),
        (StdType::ThreadBuilder, Runtime::ThreadBuilder),
        (StdType::Thread, Runtime::RustThread),
        (StdType::ThreadId, Runtime::ThreadId),
        (StdType::LocalKey, Runtime::LocalKey),
        (StdType::PanicHookInfo, Runtime::PanicHookInfo),
        (StdType::PanicLocation, Runtime::Location),
        (StdType::Condvar, Runtime::Condvar),
        (StdType::WaitTimeoutResult, Runtime::WaitTimeoutResult),
        (StdType::Barrier, Runtime::Barrier),
        (StdType::BarrierWaitResult, Runtime::BarrierWaitResult),
        (StdType::Sender, Runtime::Sender),
        (StdType::SyncSender, Runtime::SyncSender),
        (StdType::Receiver, Runtime::Receiver),
        (StdType::SendError, Runtime::SendError),
        (StdType::TrySendError, Runtime::TrySendError),
        (StdType::RecvError, Runtime::RecvError),
        (StdType::TryRecvError, Runtime::TryRecvError),
        (StdType::RecvTimeoutError, Runtime::RecvTimeoutError),
        (StdType::Atomic, Runtime::RustAtomic),
        (StdType::AtomicOrdering, Runtime::AtomicOrdering),
        (StdType::IoError, Runtime::IoError),
        (StdType::AccessError, Runtime::AccessError),
    ]
    .into_iter()
    .find(|(known, _)| *known == std_type)
    .map(|(_, runtime)| runtime)
}

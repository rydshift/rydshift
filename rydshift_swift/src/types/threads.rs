//! The types of threads, of what they wait on and hand each other, of the panic hook, and the
//! `io::Error` a thread's builder may give: each the runtime's, generic at no more than what it
//! holds.

use rydshift_ir::std_item::StdType;

use crate::runtime::{Concurrency, Runtime};

/// The runtime's type of `std_type`, where it is a type of threads.
pub(crate) fn threaded(std_type: StdType) -> Option<Runtime> {
    [
        (
            StdType::JoinHandle,
            Runtime::Concurrency(Concurrency::JoinHandle),
        ),
        (
            StdType::ScopedJoinHandle,
            Runtime::Concurrency(Concurrency::ScopedJoinHandle),
        ),
        (
            StdType::ThreadScope,
            Runtime::Concurrency(Concurrency::ThreadScope),
        ),
        (
            StdType::ThreadBuilder,
            Runtime::Concurrency(Concurrency::ThreadBuilder),
        ),
        (
            StdType::Thread,
            Runtime::Concurrency(Concurrency::RustThread),
        ),
        (
            StdType::ThreadId,
            Runtime::Concurrency(Concurrency::ThreadId),
        ),
        (
            StdType::LocalKey,
            Runtime::Concurrency(Concurrency::LocalKey),
        ),
        (StdType::PanicHookInfo, Runtime::PanicHookInfo),
        (StdType::PanicLocation, Runtime::Location),
        (StdType::Condvar, Runtime::Concurrency(Concurrency::Condvar)),
        (
            StdType::WaitTimeoutResult,
            Runtime::Concurrency(Concurrency::WaitTimeoutResult),
        ),
        (StdType::Barrier, Runtime::Concurrency(Concurrency::Barrier)),
        (StdType::Once, Runtime::Concurrency(Concurrency::Once)),
        (
            StdType::OnceState,
            Runtime::Concurrency(Concurrency::OnceState),
        ),
        (
            StdType::BarrierWaitResult,
            Runtime::Concurrency(Concurrency::BarrierWaitResult),
        ),
        (StdType::Sender, Runtime::Concurrency(Concurrency::Sender)),
        (
            StdType::SyncSender,
            Runtime::Concurrency(Concurrency::SyncSender),
        ),
        (
            StdType::Receiver,
            Runtime::Concurrency(Concurrency::Receiver),
        ),
        (
            StdType::SendError,
            Runtime::Concurrency(Concurrency::SendError),
        ),
        (
            StdType::TrySendError,
            Runtime::Concurrency(Concurrency::TrySendError),
        ),
        (
            StdType::RecvError,
            Runtime::Concurrency(Concurrency::RecvError),
        ),
        (
            StdType::TryRecvError,
            Runtime::Concurrency(Concurrency::TryRecvError),
        ),
        (
            StdType::RecvTimeoutError,
            Runtime::Concurrency(Concurrency::RecvTimeoutError),
        ),
        (
            StdType::Atomic,
            Runtime::Concurrency(Concurrency::RustAtomic),
        ),
        (
            StdType::AtomicOrdering,
            Runtime::Concurrency(Concurrency::AtomicOrdering),
        ),
        (StdType::IoError, Runtime::IoError),
        (
            StdType::AccessError,
            Runtime::Concurrency(Concurrency::AccessError),
        ),
    ]
    .into_iter()
    .find(|(known, _)| *known == std_type)
    .map(|(_, runtime)| runtime)
}

//! What threads wait on and hand each other values through: `Condvar`, `Barrier` and the
//! channels of `std::sync::mpsc`. `Mutex` and `RwLock` are `library.rs`'s.

parsed_items! {
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum SyncFunction {
        CondvarNew = "std::sync::poison::condvar::Condvar::new",
        /// `wait` takes the guard, gives up its lock while the thread waits, and gives the guard
        /// back, poisoned as the lock is.
        CondvarWait = "std::sync::poison::condvar::Condvar::wait",
        CondvarWaitWhile = "std::sync::poison::condvar::Condvar::wait_while",
        CondvarWaitTimeout = "std::sync::poison::condvar::Condvar::wait_timeout",
        CondvarWaitTimeoutMs = "std::sync::poison::condvar::Condvar::wait_timeout_ms",
        CondvarWaitTimeoutWhile = "std::sync::poison::condvar::Condvar::wait_timeout_while",
        CondvarNotifyOne = "std::sync::poison::condvar::Condvar::notify_one",
        CondvarNotifyAll = "std::sync::poison::condvar::Condvar::notify_all",
        WaitTimeoutResultTimedOut = "std::sync::WaitTimeoutResult::timed_out",
        BarrierNew = "std::sync::barrier::Barrier::new",
        BarrierWait = "std::sync::barrier::Barrier::wait",
        BarrierWaitResultIsLeader = "std::sync::barrier::BarrierWaitResult::is_leader",
        /// A channel with no bound: a send never waits.
        Channel = "std::sync::mpsc::channel",
        /// A channel of `bound` values, a send waiting while it is full; of none, each send
        /// waits for the receive that takes it.
        SyncChannel = "std::sync::mpsc::sync_channel",
        SenderSend = "std::sync::mpsc::Sender::send",
        SyncSenderSend = "std::sync::mpsc::SyncSender::send",
        SyncSenderTrySend = "std::sync::mpsc::SyncSender::try_send",
        ReceiverRecv = "std::sync::mpsc::Receiver::recv",
        ReceiverTryRecv = "std::sync::mpsc::Receiver::try_recv",
        ReceiverRecvTimeout = "std::sync::mpsc::Receiver::recv_timeout",
        /// What `recv` gives, until every sender is gone.
        ReceiverIter = "std::sync::mpsc::Receiver::iter",
        /// What `try_recv` gives, until the channel is empty.
        ReceiverTryIter = "std::sync::mpsc::Receiver::try_iter",
    }
}

/// A standard iterator that holds a channel's receiver, whose drop disconnects the channel
/// whatever its messages are: `Receiver::into_iter`'s.
pub fn holds_receiver(path: &str) -> bool {
    path == "std::sync::mpsc::IntoIter"
}

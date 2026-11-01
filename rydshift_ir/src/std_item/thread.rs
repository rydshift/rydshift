//! Threads of the program, and each thread's own statics: `std::thread`.

parsed_items! {
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum ThreadFunction {
        Spawn = "std::thread::functions::spawn",
        Sleep = "std::thread::functions::sleep",
        SleepMs = "std::thread::functions::sleep_ms",
        Park = "std::thread::functions::park",
        ParkTimeout = "std::thread::functions::park_timeout",
        AvailableParallelism = "std::thread::functions::available_parallelism",
        Current = "std::thread::current::current",
        /// `thread::scope`: runs its closure with a scope whose threads it joins before it
        /// returns, and panics once they are joined when one of them panicked.
        Scope = "std::thread::scoped::scope",
        ScopeSpawn = "std::thread::scoped::Scope::spawn",
        ScopedJoinHandleJoin = "std::thread::scoped::ScopedJoinHandle::join",
        ScopedJoinHandleIsFinished = "std::thread::scoped::ScopedJoinHandle::is_finished",
        ScopedJoinHandleThread = "std::thread::scoped::ScopedJoinHandle::thread",
        JoinHandleJoin = "std::thread::join_handle::JoinHandle::join",
        JoinHandleIsFinished = "std::thread::join_handle::JoinHandle::is_finished",
        JoinHandleThread = "std::thread::join_handle::JoinHandle::thread",
        BuilderNew = "std::thread::builder::Builder::new",
        BuilderName = "std::thread::builder::Builder::name",
        BuilderStackSize = "std::thread::builder::Builder::stack_size",
        BuilderSpawn = "std::thread::builder::Builder::spawn",
        BuilderSpawnScoped = "std::thread::builder::Builder::spawn_scoped",
        ThreadName = "std::thread::thread::Thread::name",
        ThreadId = "std::thread::thread::Thread::id",
        ThreadUnpark = "std::thread::thread::Thread::unpark",
        ThreadIdAsU64 = "std::thread::id::ThreadId::as_u64",
        /// `LocalKey::with`: the calling thread's value of a `thread_local!`, made by its
        /// initializer the first time the thread reads it.
        LocalKeyWith = "std::thread::local::LocalKey::with",
        LocalKeyTryWith = "std::thread::local::LocalKey::try_with",
        /// `set`, `take` and `replace` of a `LocalKey` of a `Cell` or of a `RefCell`, which
        /// the key's type argument says: an inherent method is known by its type's path alone.
        LocalKeySet = "std::thread::local::LocalKey::set",
        LocalKeyTake = "std::thread::local::LocalKey::take",
        LocalKeyReplace = "std::thread::local::LocalKey::replace",
        /// `get` and `update` of a `LocalKey<Cell<T>>`.
        LocalKeyGet = "std::thread::local::LocalKey::get",
        LocalKeyUpdate = "std::thread::local::LocalKey::update",
        /// `with_borrow` and `with_borrow_mut` of a `LocalKey<RefCell<T>>`.
        LocalKeyWithBorrow = "std::thread::local::LocalKey::with_borrow",
        LocalKeyWithBorrowMut = "std::thread::local::LocalKey::with_borrow_mut",
    }
}

impl ThreadFunction {
    /// Whether it keeps every value it is given: the setters of a thread's own cell drop what
    /// the cell held, and a thread's name replaces the one the builder had.
    pub(super) fn keeps_values(self) -> bool {
        match self {
            Self::LocalKeySet | Self::BuilderName => false,
            Self::Spawn
            | Self::Sleep
            | Self::SleepMs
            | Self::Park
            | Self::ParkTimeout
            | Self::AvailableParallelism
            | Self::Current
            | Self::Scope
            | Self::ScopeSpawn
            | Self::ScopedJoinHandleJoin
            | Self::ScopedJoinHandleIsFinished
            | Self::ScopedJoinHandleThread
            | Self::JoinHandleJoin
            | Self::JoinHandleIsFinished
            | Self::JoinHandleThread
            | Self::BuilderNew
            | Self::BuilderStackSize
            | Self::BuilderSpawn
            | Self::BuilderSpawnScoped
            | Self::ThreadName
            | Self::ThreadId
            | Self::ThreadUnpark
            | Self::ThreadIdAsU64
            | Self::LocalKeyWith
            | Self::LocalKeyTryWith
            | Self::LocalKeyTake
            | Self::LocalKeyReplace
            | Self::LocalKeyGet
            | Self::LocalKeyUpdate
            | Self::LocalKeyWithBorrow
            | Self::LocalKeyWithBorrowMut => true,
        }
    }
}

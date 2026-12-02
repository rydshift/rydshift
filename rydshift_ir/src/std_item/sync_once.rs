//! `Once`, which runs a closure the first time it is asked to and never again. A closure that
//! panics poisons it: `call_once` and `wait` refuse a poisoned `Once`, and `call_once_force` runs
//! its closure anyway, telling it so through the `OnceState` it lends. Translated code has one
//! thread, so what waits for a closure another thread runs waits forever.

parsed_items! {
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum SyncOnceFunction {
        New = "std::sync::once::Once::new",
        CallOnce = "std::sync::once::Once::call_once",
        CallOnceForce = "std::sync::once::Once::call_once_force",
        IsCompleted = "std::sync::once::Once::is_completed",
        Wait = "std::sync::once::Once::wait",
        WaitForce = "std::sync::once::Once::wait_force",
        StateIsPoisoned = "std::sync::once::OnceState::is_poisoned",
    }
}

impl SyncOnceFunction {
    /// Whether the function is handed a closure, which it drops uncalled where the `Once` is
    /// complete, or poisoned for `call_once`.
    pub const fn takes_closure(self) -> bool {
        matches!(self, Self::CallOnce | Self::CallOnceForce)
    }
}

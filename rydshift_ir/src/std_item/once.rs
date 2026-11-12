//! The cells written once: `OnceCell` and `OnceLock`, which are set by a value or by a closure the
//! first time one is asked of them, and `LazyCell` and `LazyLock`, made with the closure that
//! makes their value the first time it is read. A `Lock` is its `Cell` where the program has one
//! thread; what differs is what initializing one from within its own closure does.

parsed_items! {
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum OnceFunction {
        New = "core::cell::once::OnceCell::new" | "std::sync::once_lock::OnceLock::new",
        Get = "core::cell::once::OnceCell::get" | "std::sync::once_lock::OnceLock::get",
        GetMut = "core::cell::once::OnceCell::get_mut" | "std::sync::once_lock::OnceLock::get_mut",
        Set = "core::cell::once::OnceCell::set" | "std::sync::once_lock::OnceLock::set",
        GetOrInit = "core::cell::once::OnceCell::get_or_init"
            | "std::sync::once_lock::OnceLock::get_or_init",
        GetMutOrInit = "core::cell::once::OnceCell::get_mut_or_init"
            | "std::sync::once_lock::OnceLock::get_mut_or_init",
        Take = "core::cell::once::OnceCell::take" | "std::sync::once_lock::OnceLock::take",
        IntoInner = "core::cell::once::OnceCell::into_inner"
            | "std::sync::once_lock::OnceLock::into_inner",
        LazyNew = "core::cell::lazy::LazyCell::new" | "std::sync::lazy_lock::LazyLock::new",
        /// `force`, and `Deref` of a lazy cell, which is its `force`.
        LazyForce = "core::cell::lazy::LazyCell::force" | "std::sync::lazy_lock::LazyLock::force",
        LazyForceMut = "core::cell::lazy::LazyCell::force_mut"
            | "std::sync::lazy_lock::LazyLock::force_mut",
        LazyGet = "core::cell::lazy::LazyCell::get" | "std::sync::lazy_lock::LazyLock::get",
        LazyGetMut = "core::cell::lazy::LazyCell::get_mut"
            | "std::sync::lazy_lock::LazyLock::get_mut",
        LazyIntoInner = "core::cell::lazy::LazyCell::into_inner"
            | "std::sync::lazy_lock::LazyLock::into_inner",
    }
}

impl OnceFunction {
    /// Whether the function keeps every value it is handed or holds: `set` gives back what it
    /// could not store, and a lazy cell's `into_inner` its closure or its value. What initializes
    /// a cell drops its closure uncalled where the cell holds a value.
    pub(super) const fn keeps_values(self) -> bool {
        !matches!(self, Self::GetOrInit | Self::GetMutOrInit)
    }
}

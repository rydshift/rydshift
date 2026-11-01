//! The atomics of `core::sync::atomic`: a value threads read and change without a lock, each
//! access ordered as its `Ordering` says. Every one is `Atomic<T>` (`AtomicU64` is
//! `Atomic<u64>`), so a method is known by its name and the atomic by its type argument: a
//! `bool` or an integer, as `AtomicPtr`'s raw pointer is a need of its own.

named_methods! {
    /// A method of an atomic, the same for every type that has it.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum AtomicMethod {
        New = "new",
        Load = "load",
        Store = "store",
        Swap = "swap",
        CompareExchange = "compare_exchange",
        CompareExchangeWeak = "compare_exchange_weak",
        FetchAdd = "fetch_add",
        FetchSub = "fetch_sub",
        FetchAnd = "fetch_and",
        FetchNand = "fetch_nand",
        FetchOr = "fetch_or",
        FetchXor = "fetch_xor",
        FetchMax = "fetch_max",
        FetchMin = "fetch_min",
        FetchNot = "fetch_not",
        /// Calls its closure with the value until a compare-exchange of what it gives holds,
        /// or it gives `None`.
        FetchUpdate = "fetch_update",
        Update = "update",
        TryUpdate = "try_update",
        GetMut = "get_mut",
        IntoInner = "into_inner",
    }
}

/// A method of an atomic, or a fence, which orders the thread's accesses around it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum AtomicFunction {
    Method(AtomicMethod),
    Fence,
    CompilerFence,
}

impl AtomicFunction {
    /// The atomic function at `path`.
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "core::sync::atomic::fence" => Some(Self::Fence),
            "core::sync::atomic::compiler_fence" => Some(Self::CompilerFence),
            _ => path
                .strip_prefix("core::sync::atomic::Atomic::")
                .and_then(AtomicMethod::parse)
                .map(Self::Method),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AtomicFunction, AtomicMethod};

    #[test]
    fn an_atomic_method_is_known_by_its_name() {
        assert_eq!(
            AtomicFunction::parse("core::sync::atomic::Atomic::fetch_add"),
            Some(AtomicFunction::Method(AtomicMethod::FetchAdd))
        );
        assert_eq!(
            AtomicFunction::parse("core::sync::atomic::fence"),
            Some(AtomicFunction::Fence)
        );
        assert_eq!(AtomicFunction::parse("other::Atomic::load"), None);
    }
}

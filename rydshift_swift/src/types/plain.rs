//! The standard types that are each the runtime's of the same shape: generic at what the Rust
//! type holds, or at nothing.

use rydshift_ir::std_item::StdType;

use crate::runtime::Runtime;

/// What the runtime's type is generic at.
#[derive(Clone, Copy)]
pub(super) enum Holds {
    /// Each of the Rust type's arguments.
    Arguments,
    Nothing,
}

/// The runtime's type of `std_type`, and what it is generic at, where it is one of these.
pub(super) fn plain(std_type: StdType) -> Option<(Runtime, Holds)> {
    [
        (StdType::FmtError, Runtime::FmtError, Holds::Nothing),
        (StdType::Layout, Runtime::RustLayout, Holds::Nothing),
        (StdType::IpAddr, Runtime::IpAddr, Holds::Nothing),
        (StdType::Ipv4Addr, Runtime::Ipv4Addr, Holds::Nothing),
        (StdType::Ipv6Addr, Runtime::Ipv6Addr, Holds::Nothing),
        (StdType::Stdout, Runtime::Stdout, Holds::Nothing),
        (StdType::StdoutLock, Runtime::StdoutLock, Holds::Nothing),
        (StdType::Stderr, Runtime::Stderr, Holds::Nothing),
        (StdType::StderrLock, Runtime::StderrLock, Holds::Nothing),
        (
            StdType::TryFromIntError,
            Runtime::TryFromIntError,
            Holds::Nothing,
        ),
        (
            StdType::ParseIntError,
            Runtime::ParseIntError,
            Holds::Nothing,
        ),
        (StdType::BorrowError, Runtime::BorrowError, Holds::Nothing),
        (
            StdType::BorrowMutError,
            Runtime::BorrowMutError,
            Holds::Nothing,
        ),
        (
            StdType::ParseFloatError,
            Runtime::ParseFloatError,
            Holds::Nothing,
        ),
        (
            StdType::ParseBoolError,
            Runtime::ParseBoolError,
            Holds::Nothing,
        ),
        (
            StdType::ParseCharError,
            Runtime::ParseCharError,
            Holds::Nothing,
        ),
        (
            StdType::CharTryFromError,
            Runtime::CharTryFromError,
            Holds::Nothing,
        ),
        (
            StdType::TryFromCharError,
            Runtime::TryFromCharError,
            Holds::Nothing,
        ),
        (StdType::Ordering, Runtime::Ordering, Holds::Nothing),
        (StdType::Duration, Runtime::RustDuration, Holds::Nothing),
        (StdType::TypeId, Runtime::TypeId, Holds::Nothing),
        (StdType::Rc, Runtime::Rc, Holds::Arguments),
        (StdType::Weak, Runtime::Weak, Holds::Arguments),
        (StdType::Cell, Runtime::Cell, Holds::Arguments),
        (StdType::RefCell, Runtime::RefCell, Holds::Arguments),
        (StdType::Ref, Runtime::Ref, Holds::Arguments),
        (StdType::RefMut, Runtime::RefMut, Holds::Arguments),
        (StdType::Mutex, Runtime::Mutex, Holds::Arguments),
        (StdType::MutexGuard, Runtime::MutexGuard, Holds::Arguments),
        (StdType::RwLock, Runtime::RwLock, Holds::Arguments),
        (
            StdType::RwLockReadGuard,
            Runtime::RwLockReadGuard,
            Holds::Arguments,
        ),
        (
            StdType::RwLockWriteGuard,
            Runtime::RwLockWriteGuard,
            Holds::Arguments,
        ),
        (StdType::PoisonError, Runtime::PoisonError, Holds::Arguments),
        (
            StdType::TryLockError,
            Runtime::TryLockError,
            Holds::Arguments,
        ),
        (StdType::Instant, Runtime::Instant, Holds::Nothing),
        (StdType::SystemTime, Runtime::SystemTime, Holds::Nothing),
        (
            StdType::SystemTimeError,
            Runtime::SystemTimeError,
            Holds::Nothing,
        ),
        (
            StdType::DefaultHasher,
            Runtime::DefaultHasher,
            Holds::Nothing,
        ),
        (StdType::RandomState, Runtime::RandomState, Holds::Nothing),
        (
            StdType::BuildHasherDefault,
            Runtime::BuildHasherDefault,
            Holds::Arguments,
        ),
        (StdType::HashMap, Runtime::HashMap, Holds::Arguments),
        (StdType::HashSet, Runtime::HashSet, Holds::Arguments),
        (StdType::VecDeque, Runtime::VecDeque, Holds::Arguments),
        (StdType::BTreeMap, Runtime::BTreeMap, Holds::Arguments),
        (StdType::BTreeSet, Runtime::BTreeSet, Holds::Arguments),
        (StdType::BinaryHeap, Runtime::BinaryHeap, Holds::Arguments),
        (StdType::PeekMut, Runtime::PeekMut, Holds::Arguments),
    ]
    .into_iter()
    .find(|(known, _, _)| *known == std_type)
    .map(|(_, runtime, holds)| (runtime, holds))
}

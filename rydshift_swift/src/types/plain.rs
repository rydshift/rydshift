//! The standard types that are each the runtime's of the same shape: generic at what the Rust
//! type holds, or at nothing.

use rydshift_ir::std_item::StdType;

use crate::runtime::{Concurrency, LayoutName, Reading, Runtime};

/// What the runtime's type is generic at.
#[derive(Clone, Copy)]
pub(crate) enum Holds {
    /// Each of the Rust type's arguments.
    Arguments,
    /// Its first: what a lazy cell makes, beside the closure it is a value of.
    First,
    Nothing,
}

/// The runtime's type of `std_type`, and what it is generic at, where it is one of these.
pub(crate) fn plain(std_type: StdType) -> Option<(Runtime, Holds)> {
    [
        (StdType::FmtError, Runtime::FmtError, Holds::Nothing),
        (
            StdType::Layout,
            Runtime::Layout(LayoutName::RustLayout),
            Holds::Nothing,
        ),
        (StdType::IpAddr, Runtime::IpAddr, Holds::Nothing),
        (StdType::Ipv4Addr, Runtime::Ipv4Addr, Holds::Nothing),
        (StdType::Ipv6Addr, Runtime::Ipv6Addr, Holds::Nothing),
        (
            StdType::Ipv6MulticastScope,
            Runtime::Ipv6MulticastScope,
            Holds::Nothing,
        ),
        (StdType::SocketAddr, Runtime::SocketAddr, Holds::Nothing),
        (StdType::SocketAddrV4, Runtime::SocketAddrV4, Holds::Nothing),
        (StdType::SocketAddrV6, Runtime::SocketAddrV6, Holds::Nothing),
        (
            StdType::AddrParseError,
            Runtime::AddrParseError,
            Holds::Nothing,
        ),
        (
            StdType::TryReserveError,
            Runtime::TryReserveError,
            Holds::Nothing,
        ),
        (StdType::Stdout, Runtime::Stdout, Holds::Nothing),
        (StdType::StdoutLock, Runtime::StdoutLock, Holds::Nothing),
        (
            StdType::Stdin,
            Runtime::Reading(Reading::Stdin),
            Holds::Nothing,
        ),
        (
            StdType::StdinLock,
            Runtime::Reading(Reading::StdinLock),
            Holds::Nothing,
        ),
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
            StdType::DecodeUtf16Error,
            Runtime::DecodeUtf16Error,
            Holds::Nothing,
        ),
        (StdType::Utf8Chunk, Runtime::Utf8Chunk, Holds::Nothing),
        (
            StdType::CharTryFromError,
            Runtime::CharTryFromError,
            Holds::Nothing,
        ),
        (
            StdType::TryFromSliceError,
            Runtime::TryFromSliceError,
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
        (StdType::OnceCell, Runtime::OnceCell, Holds::Arguments),
        (StdType::OnceLock, Runtime::OnceCell, Holds::Arguments),
        (StdType::LazyCell, Runtime::LazyCell, Holds::First),
        (StdType::LazyLock, Runtime::LazyCell, Holds::First),
        (StdType::Ref, Runtime::Ref, Holds::Arguments),
        (StdType::RefMut, Runtime::RefMut, Holds::Arguments),
        (
            StdType::Mutex,
            Runtime::Concurrency(Concurrency::Mutex),
            Holds::Arguments,
        ),
        (
            StdType::MutexGuard,
            Runtime::Concurrency(Concurrency::MutexGuard),
            Holds::Arguments,
        ),
        (
            StdType::RwLock,
            Runtime::Concurrency(Concurrency::RwLock),
            Holds::Arguments,
        ),
        (
            StdType::RwLockReadGuard,
            Runtime::Concurrency(Concurrency::RwLockReadGuard),
            Holds::Arguments,
        ),
        (
            StdType::RwLockWriteGuard,
            Runtime::Concurrency(Concurrency::RwLockWriteGuard),
            Holds::Arguments,
        ),
        (
            StdType::PoisonError,
            Runtime::Concurrency(Concurrency::PoisonError),
            Holds::Arguments,
        ),
        (
            StdType::TryLockError,
            Runtime::Concurrency(Concurrency::TryLockError),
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
        (StdType::LinkedList, Runtime::LinkedList, Holds::Arguments),
        (StdType::BTreeMap, Runtime::BTreeMap, Holds::Arguments),
        (StdType::BTreeSet, Runtime::BTreeSet, Holds::Arguments),
        (StdType::BinaryHeap, Runtime::BinaryHeap, Holds::Arguments),
        (StdType::PeekMut, Runtime::PeekMut, Holds::Arguments),
        (
            StdType::Cursor,
            Runtime::Reading(Reading::Cursor),
            Holds::Arguments,
        ),
        (
            StdType::SeekFrom,
            Runtime::Reading(Reading::SeekFrom),
            Holds::Nothing,
        ),
        (
            StdType::IoEmpty,
            Runtime::Reading(Reading::IoEmpty),
            Holds::Nothing,
        ),
        (
            StdType::IoRepeat,
            Runtime::Reading(Reading::IoRepeat),
            Holds::Nothing,
        ),
        (
            StdType::IoSink,
            Runtime::Reading(Reading::IoSink),
            Holds::Nothing,
        ),
        (
            StdType::IoTake,
            Runtime::Reading(Reading::IoTake),
            Holds::Arguments,
        ),
        (
            StdType::BufReader,
            Runtime::Reading(Reading::BufReader),
            Holds::Arguments,
        ),
        (
            StdType::BufWriter,
            Runtime::Reading(Reading::BufWriter),
            Holds::Arguments,
        ),
        (
            StdType::LineWriter,
            Runtime::Reading(Reading::LineWriter),
            Holds::Arguments,
        ),
        (
            StdType::BorrowedBuf,
            Runtime::Reading(Reading::BorrowedBuf),
            Holds::Arguments,
        ),
        (
            StdType::BorrowedCursor,
            Runtime::Reading(Reading::BorrowedCursor),
            Holds::Arguments,
        ),
        (
            StdType::IntoInnerError,
            Runtime::Reading(Reading::IntoInnerError),
            Holds::Arguments,
        ),
        (
            StdType::WriterPanicked,
            Runtime::Reading(Reading::WriterPanicked),
            Holds::Nothing,
        ),
        (
            StdType::IoChain,
            Runtime::Reading(Reading::IoChain),
            Holds::Arguments,
        ),
    ]
    .into_iter()
    .find(|(known, _, _)| *known == std_type)
    .map(|(_, runtime, holds)| (runtime, holds))
}

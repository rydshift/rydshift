//! The plain values of the standard library, by what their impls are.

use super::super::super::Witnessed;
use crate::runtime::{Concurrency, Reading, Runtime};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::proc_macro::ProcMacroType;

/// A plain value of the standard library's, by what its impls are.
pub(in crate::witnesses::standard) enum Plain {
    /// A span or a point of time: a value its derives compare and hash.
    Timed(Runtime),
    /// `fmt::Error`: compared and hashed by its derives, and written by its `Display` too.
    FmtError,
    /// An error a conversion or a parse reports: `Copy` is asked only of those Rust's are.
    Error(Runtime),
    /// What `SystemTime::duration_since` reports: formatted and cloned.
    SystemTimeError,
    /// A `TypeId`: compared, ordered, hashed and formatted as Rust's, by rustc's hash.
    TypeId,
    Ordering,
    /// An `io::ErrorKind`, held as its name: written as Rust's, copied and compared as the name,
    /// ordered and hashed by where `ErrorKind` declares it.
    IoErrorKind,
    /// An enum with no fields held as its variant's name, which its derives write, copy and
    /// compare: an `FpCategory`, an `IntErrorKind`, a `Delimiter`, a `Spacing`.
    NamedVariant,
    /// A `Discriminant`, its discriminant's: compared, hashed and formatted as it.
    Discriminant,
    /// A `Poll`, as its derives make its impls, over those of what it holds.
    Poll,
    /// A `NonZero`, a `Wrapping` or a `Saturating`, the integer it holds, whose impls write,
    /// compare and hash it as the integer.
    Integer,
    /// `!` or `Infallible`, which no value has, so no impl of it is asked of one: Swift's `Never`
    /// copies, compares and orders as itself.
    Never,
    /// An atomic, whose `Debug` is written for each integer it may hold, and writes its value by
    /// that integer's.
    Atomic,
    /// A type of `std::thread`'s or of `std::sync`'s that has the impls `has` lists, each a
    /// witness of the runtime's type; one `generic` at what it holds names its arguments, and
    /// those of `over` are bounded by the same impl of what it holds, whose witness they take.
    Library {
        runtime: Runtime,
        generic: bool,
        has: &'static [Witnessed],
        over: &'static [Witnessed],
    },
}

const DEBUG: Witnessed = Witnessed::Format(FmtTrait::Debug);
const DISPLAY: Witnessed = Witnessed::Format(FmtTrait::Display);
/// What an address derives or implements as its derive would: written, copied, compared,
/// ordered and hashed.
const ADDRESS: &[Witnessed] = &[
    DEBUG,
    DISPLAY,
    Witnessed::Clone,
    Witnessed::Copy,
    Witnessed::PartialEq,
    Witnessed::PartialOrd,
    Witnessed::Ord,
    Witnessed::Hash,
];

impl Plain {
    /// The plain value of `std_type`, where it is one.
    pub(in crate::witnesses::standard) fn of(std_type: StdType) -> Option<Plain> {
        let library = |runtime: Runtime, has: &'static [Witnessed]| Plain::Library {
            runtime,
            generic: false,
            has,
            over: &[],
        };
        let generic = |runtime: Runtime, has: &'static [Witnessed]| Plain::Library {
            runtime,
            generic: true,
            has,
            over: &[],
        };
        // A channel's error derives what it compares and copies over what it holds.
        let holding = |runtime: Runtime| Plain::Library {
            runtime,
            generic: true,
            has: &[
                DEBUG,
                DISPLAY,
                Witnessed::Clone,
                Witnessed::Copy,
                Witnessed::PartialEq,
            ],
            over: &[Witnessed::Clone, Witnessed::Copy, Witnessed::PartialEq],
        };
        let copied = &[
            DEBUG,
            Witnessed::Clone,
            Witnessed::Copy,
            Witnessed::PartialEq,
        ];
        let failure = &[
            DEBUG,
            DISPLAY,
            Witnessed::Clone,
            Witnessed::Copy,
            Witnessed::PartialEq,
        ];
        [
            (StdType::Duration, Plain::Timed(Runtime::RustDuration)),
            (StdType::TypeId, Plain::TypeId),
            (StdType::FmtError, Plain::FmtError),
            (StdType::Instant, Plain::Timed(Runtime::Instant)),
            (StdType::SystemTime, Plain::Timed(Runtime::SystemTime)),
            (StdType::SystemTimeError, Plain::SystemTimeError),
            (
                StdType::TryFromIntError,
                Plain::Error(Runtime::TryFromIntError),
            ),
            (
                StdType::TryFromCharError,
                Plain::Error(Runtime::TryFromCharError),
            ),
            (
                StdType::CharTryFromError,
                Plain::Error(Runtime::CharTryFromError),
            ),
            (
                StdType::TryFromSliceError,
                Plain::Error(Runtime::TryFromSliceError),
            ),
            (StdType::ParseIntError, Plain::Error(Runtime::ParseIntError)),
            (
                StdType::ParseFloatError,
                Plain::Error(Runtime::ParseFloatError),
            ),
            (
                StdType::ParseBoolError,
                Plain::Error(Runtime::ParseBoolError),
            ),
            (
                StdType::ParseCharError,
                Plain::Error(Runtime::ParseCharError),
            ),
            (
                StdType::DecodeUtf16Error,
                Plain::Error(Runtime::DecodeUtf16Error),
            ),
            (
                StdType::Utf8Chunk,
                library(
                    Runtime::Utf8Chunk,
                    &[DEBUG, Witnessed::Clone, Witnessed::PartialEq],
                ),
            ),
            (StdType::Utf8Error, Plain::Error(Runtime::Utf8Error)),
            (StdType::FromUtf8Error, Plain::Error(Runtime::FromUtf8Error)),
            (StdType::Ordering, Plain::Ordering),
            (StdType::IoErrorKind, Plain::IoErrorKind),
            (StdType::FpCategory, Plain::NamedVariant),
            (StdType::IntErrorKind, Plain::NamedVariant),
            (
                StdType::ProcMacro(ProcMacroType::Delimiter),
                Plain::NamedVariant,
            ),
            (
                StdType::ProcMacro(ProcMacroType::Spacing),
                Plain::NamedVariant,
            ),
            (StdType::ProcMacro(ProcMacroType::Span), Plain::Never),
            (StdType::ProcMacro(ProcMacroType::Group), Plain::Never),
            (StdType::ProcMacro(ProcMacroType::Punct), Plain::Never),
            (StdType::ProcMacro(ProcMacroType::Ident), Plain::Never),
            (StdType::ProcMacro(ProcMacroType::Literal), Plain::Never),
            (StdType::ProcMacro(ProcMacroType::TokenTree), Plain::Never),
            (StdType::ProcMacro(ProcMacroType::LexError), Plain::Never),
            (StdType::Discriminant, Plain::Discriminant),
            (StdType::Poll, Plain::Poll),
            (StdType::NonZero, Plain::Integer),
            (StdType::Wrapping, Plain::Integer),
            (StdType::Saturating, Plain::Integer),
            (StdType::ExitCode, Plain::Error(Runtime::ExitCode)),
            (
                StdType::ThreadId,
                library(
                    Runtime::Concurrency(Concurrency::ThreadId),
                    &[
                        DEBUG,
                        Witnessed::Clone,
                        Witnessed::Copy,
                        Witnessed::PartialEq,
                        Witnessed::Hash,
                    ],
                ),
            ),
            (
                StdType::Thread,
                library(
                    Runtime::Concurrency(Concurrency::RustThread),
                    &[DEBUG, Witnessed::Clone],
                ),
            ),
            (
                StdType::Condvar,
                library(Runtime::Concurrency(Concurrency::Condvar), &[DEBUG]),
            ),
            (
                StdType::WaitTimeoutResult,
                library(Runtime::Concurrency(Concurrency::WaitTimeoutResult), copied),
            ),
            (
                StdType::Barrier,
                library(Runtime::Concurrency(Concurrency::Barrier), &[DEBUG]),
            ),
            (
                StdType::Once,
                library(Runtime::Concurrency(Concurrency::Once), &[DEBUG]),
            ),
            (
                StdType::OnceState,
                library(Runtime::Concurrency(Concurrency::OnceState), &[DEBUG]),
            ),
            (
                StdType::BarrierWaitResult,
                library(
                    Runtime::Concurrency(Concurrency::BarrierWaitResult),
                    &[DEBUG],
                ),
            ),
            (
                StdType::Sender,
                generic(
                    Runtime::Concurrency(Concurrency::Sender),
                    &[DEBUG, Witnessed::Clone],
                ),
            ),
            (
                StdType::SyncSender,
                generic(
                    Runtime::Concurrency(Concurrency::SyncSender),
                    &[DEBUG, Witnessed::Clone],
                ),
            ),
            (
                StdType::Receiver,
                generic(Runtime::Concurrency(Concurrency::Receiver), &[DEBUG]),
            ),
            (
                StdType::SendError,
                holding(Runtime::Concurrency(Concurrency::SendError)),
            ),
            (
                StdType::TrySendError,
                holding(Runtime::Concurrency(Concurrency::TrySendError)),
            ),
            (
                StdType::RecvError,
                library(Runtime::Concurrency(Concurrency::RecvError), failure),
            ),
            (
                StdType::BorrowError,
                library(Runtime::BorrowError, &[DEBUG, DISPLAY]),
            ),
            (
                StdType::BorrowMutError,
                library(Runtime::BorrowMutError, &[DEBUG, DISPLAY]),
            ),
            (
                StdType::TryRecvError,
                library(Runtime::Concurrency(Concurrency::TryRecvError), failure),
            ),
            (
                StdType::RecvTimeoutError,
                library(Runtime::Concurrency(Concurrency::RecvTimeoutError), failure),
            ),
            (StdType::Atomic, Plain::Atomic),
            (
                StdType::AtomicOrdering,
                library(
                    Runtime::Concurrency(Concurrency::AtomicOrdering),
                    &[
                        DEBUG,
                        Witnessed::Clone,
                        Witnessed::Copy,
                        Witnessed::PartialEq,
                        Witnessed::Hash,
                    ],
                ),
            ),
            (
                StdType::IoError,
                library(Runtime::IoError, &[DEBUG, DISPLAY]),
            ),
            (
                StdType::AccessError,
                library(Runtime::Concurrency(Concurrency::AccessError), failure),
            ),
            (StdType::IpAddr, library(Runtime::IpAddr, ADDRESS)),
            (StdType::Ipv4Addr, library(Runtime::Ipv4Addr, ADDRESS)),
            (StdType::Ipv6Addr, library(Runtime::Ipv6Addr, ADDRESS)),
            (
                StdType::Ipv6MulticastScope,
                library(
                    Runtime::Ipv6MulticastScope,
                    &[
                        DEBUG,
                        Witnessed::Clone,
                        Witnessed::Copy,
                        Witnessed::PartialEq,
                        Witnessed::PartialOrd,
                        Witnessed::Ord,
                        Witnessed::Hash,
                    ],
                ),
            ),
            (StdType::SocketAddr, library(Runtime::SocketAddr, ADDRESS)),
            (
                StdType::SocketAddrV4,
                library(Runtime::SocketAddrV4, ADDRESS),
            ),
            (
                StdType::SocketAddrV6,
                library(Runtime::SocketAddrV6, ADDRESS),
            ),
            (
                StdType::AddrParseError,
                library(
                    Runtime::AddrParseError,
                    &[DEBUG, DISPLAY, Witnessed::Clone, Witnessed::PartialEq],
                ),
            ),
            (StdType::Stdout, library(Runtime::Stdout, &[DEBUG])),
            (StdType::StdoutLock, library(Runtime::StdoutLock, &[DEBUG])),
            (StdType::Stderr, library(Runtime::Stderr, &[DEBUG])),
            (StdType::StderrLock, library(Runtime::StderrLock, &[DEBUG])),
            (
                StdType::Stdin,
                library(Runtime::Reading(Reading::Stdin), &[DEBUG]),
            ),
            (
                StdType::StdinLock,
                library(Runtime::Reading(Reading::StdinLock), &[DEBUG]),
            ),
            (
                StdType::WriterPanicked,
                library(Runtime::Reading(Reading::WriterPanicked), &[DEBUG, DISPLAY]),
            ),
            (
                StdType::TryReserveError,
                library(
                    Runtime::TryReserveError,
                    &[DEBUG, DISPLAY, Witnessed::Clone, Witnessed::PartialEq],
                ),
            ),
        ]
        .into_iter()
        .find(|(known, _)| *known == std_type)
        .map(|(_, plain)| plain)
    }
}

//! The witnesses of the standard library's impls of its plain values: spans and points of time,
//! the errors of conversions and parses, an `Ordering`, a `TypeId`, a `Discriminant`, a `Poll`,
//! a `NonZero`, a `Wrapping` or a `Saturating`, what has no values, and a thread's and what
//! threads wait on and hand each other, each the runtime's of the type it is.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::{Reading, Runtime};
use crate::swift::Type as SwiftType;

/// A plain value of the standard library's, by what its impls are.
pub(super) enum Plain {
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
    IoErrorKind,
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
    pub(super) fn of(std_type: StdType) -> Option<Plain> {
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
            (StdType::Discriminant, Plain::Discriminant),
            (StdType::Poll, Plain::Poll),
            (StdType::NonZero, Plain::Integer),
            (StdType::Wrapping, Plain::Integer),
            (StdType::Saturating, Plain::Integer),
            (StdType::ExitCode, Plain::Error(Runtime::ExitCode)),
            (
                StdType::ThreadId,
                library(
                    Runtime::ThreadId,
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
                library(Runtime::RustThread, &[DEBUG, Witnessed::Clone]),
            ),
            (StdType::Condvar, library(Runtime::Condvar, &[DEBUG])),
            (
                StdType::WaitTimeoutResult,
                library(Runtime::WaitTimeoutResult, copied),
            ),
            (StdType::Barrier, library(Runtime::Barrier, &[DEBUG])),
            (
                StdType::BarrierWaitResult,
                library(Runtime::BarrierWaitResult, &[DEBUG]),
            ),
            (
                StdType::Sender,
                generic(Runtime::Sender, &[DEBUG, Witnessed::Clone]),
            ),
            (
                StdType::SyncSender,
                generic(Runtime::SyncSender, &[DEBUG, Witnessed::Clone]),
            ),
            (StdType::Receiver, generic(Runtime::Receiver, &[DEBUG])),
            (StdType::SendError, holding(Runtime::SendError)),
            (StdType::TrySendError, holding(Runtime::TrySendError)),
            (StdType::RecvError, library(Runtime::RecvError, failure)),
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
                library(Runtime::TryRecvError, failure),
            ),
            (
                StdType::RecvTimeoutError,
                library(Runtime::RecvTimeoutError, failure),
            ),
            (StdType::Atomic, Plain::Atomic),
            (
                StdType::AtomicOrdering,
                library(
                    Runtime::AtomicOrdering,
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
            (StdType::AccessError, library(Runtime::AccessError, failure)),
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

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` of `ty`, a plain value, whose nested proofs `proof` holds.
    pub(super) fn plain_witness(
        &self,
        plain: Plain,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let name = witnessed.name();
        let absent = || {
            self.error(
                span,
                "rydshift: rustc selected a standard witness for a trait the type does not implement",
            );
            None
        };
        let own =
            |runtime: Runtime| Some(runtime_type(runtime, Vec::new()).member(name, Vec::new()));
        match plain {
            Plain::Timed(runtime) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => own(runtime),
                Witnessed::Format(_) | Witnessed::Hasher => absent(),
            },
            Plain::FmtError => match witnessed {
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => own(Runtime::FmtError),
                Witnessed::Format(_) | Witnessed::Hasher => absent(),
            },
            Plain::Error(runtime) => match witnessed {
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq => own(runtime),
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            Plain::SystemTimeError => match witnessed {
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display) | Witnessed::Clone => {
                    own(Runtime::SystemTimeError)
                }
                Witnessed::Format(_)
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            Plain::TypeId => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => own(Runtime::TypeId),
                Witnessed::Format(_) | Witnessed::Hasher => absent(),
            },
            Plain::Ordering => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => own(Runtime::Ordering),
                Witnessed::Format(_) | Witnessed::Hasher => absent(),
            },
            Plain::IoErrorKind => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => Some(
                    Runtime::IoError
                        .ty(Vec::new())
                        .member("ErrorKindDebug", Vec::new()),
                ),
                Witnessed::Format(FmtTrait::Display) => Some(
                    Runtime::IoError
                        .ty(Vec::new())
                        .member("ErrorKindDisplay", Vec::new()),
                ),
                Witnessed::Clone | Witnessed::Copy => Some(runtime_type(
                    Runtime::Copied,
                    vec![self.swift_type(ty, Some(span))?],
                )),
                Witnessed::PartialEq => Some(runtime_type(
                    Runtime::Primitive,
                    vec![self.swift_type(ty, Some(span))?],
                )),
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            Plain::Discriminant => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::Hash => Some(
                    Runtime::Discriminant
                        .ty(Vec::new())
                        .member(name, Vec::new()),
                ),
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hasher => absent(),
            },
            Plain::Never => {
                let never = || self.swift_type(ty, Some(span));
                match witnessed {
                    Witnessed::Format(FmtTrait::Debug | FmtTrait::Display) => {
                        Some(never()?.member(name, Vec::new()))
                    }
                    Witnessed::Clone | Witnessed::Copy => {
                        Some(runtime_type(Runtime::Copied, vec![never()?]))
                    }
                    Witnessed::PartialEq => Some(runtime_type(Runtime::Primitive, vec![never()?])),
                    Witnessed::PartialOrd | Witnessed::Ord => {
                        Some(runtime_type(Runtime::Ordered, vec![never()?]))
                    }
                    Witnessed::Format(_) | Witnessed::Hash | Witnessed::Hasher => absent(),
                }
            }
            Plain::Library {
                runtime,
                generic,
                has,
                over,
            } => {
                if !has.contains(&witnessed) {
                    return absent();
                }
                if over.contains(&witnessed) {
                    let Some(held) = proof.nested.first() else {
                        self.error(
                            span,
                            "rydshift: an impl of a generic type without its parameter's",
                        );
                        return None;
                    };
                    let held = self.witness_type(held, span)?;
                    Some(self.swift_type(ty, Some(span))?.member(name, vec![held]))
                } else if generic {
                    Some(self.swift_type(ty, Some(span))?.member(name, Vec::new()))
                } else {
                    own(runtime)
                }
            }
            Plain::Atomic => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => {
                    let Type::Std(_, arguments) = ty else {
                        self.error(span, "rydshift: an atomic without the value it holds");
                        return None;
                    };
                    let Some(held) = arguments.first() else {
                        self.error(span, "rydshift: an atomic without the value it holds");
                        return None;
                    };
                    let value = self.standard_witness(witnessed, held, proof, span)?;
                    Some(self.swift_type(ty, Some(span))?.member(name, vec![value]))
                }
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            Plain::Integer => {
                if let Type::Std(_, held) = ty
                    && let Some(integer) = held.first()
                {
                    let written = self.standard_witness(witnessed, integer, proof, span)?;
                    // Its `to_string` is not the integer's, which the standard library specializes.
                    return Some(if witnessed == Witnessed::Format(FmtTrait::Display) {
                        runtime_type(Runtime::Unspecialized, vec![written])
                    } else {
                        written
                    });
                }
                self.error(
                    span,
                    "rydshift: a wrapper of an integer without the integer it holds",
                );
                None
            }
            Plain::Poll => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => {
                    let Some(held) = proof.nested.first() else {
                        self.error(
                            span,
                            "rydshift: an impl of a generic type without its parameter's",
                        );
                        return None;
                    };
                    let held = self.witness_type(held, span)?;
                    Some(self.swift_type(ty, Some(span))?.member(name, vec![held]))
                }
                Witnessed::Format(_) | Witnessed::Hasher => absent(),
            },
        }
    }
}

//! The witnesses of the standard library's impls of its plain values: spans and points of time,
//! the errors of conversions and parses, an `Ordering`, a `TypeId`, a `Discriminant`, a `Poll`
//! and what has no values, each the runtime's of the type it is.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// A plain value of the standard library's, by what its impls are.
pub(super) enum Plain {
    /// A span or a point of time, or `fmt::Error`: a value its derives compare and hash.
    Timed(Runtime),
    /// An error a conversion or a parse reports: `Copy` is asked only of those Rust's are.
    Error(Runtime),
    /// What `SystemTime::duration_since` reports: formatted and cloned.
    SystemTimeError,
    /// A `TypeId`, compared alone: its order, hash and text are the compiler's hash's.
    TypeId,
    Ordering,
    /// A `Discriminant`, its discriminant's: compared, hashed and formatted as it.
    Discriminant,
    /// A `Poll`, as its derives make its impls, over those of what it holds.
    Poll,
    /// `!` or `Infallible`, which no value has, so no impl of it is asked of one: Swift's `Never`
    /// copies, compares and orders as itself.
    Never,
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
        let unsupported = || {
            self.unsupported(
                Some(span),
                &format!("the standard library's `{name}` of this type"),
            )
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
                Witnessed::Format(_) | Witnessed::Hasher => unsupported(),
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
                | Witnessed::Hasher => unsupported(),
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
                | Witnessed::Hasher => unsupported(),
            },
            Plain::TypeId => match witnessed {
                Witnessed::Clone | Witnessed::Copy | Witnessed::PartialEq => own(Runtime::TypeId),
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => unsupported(),
            },
            Plain::Ordering => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => own(Runtime::Ordering),
                Witnessed::Format(_) | Witnessed::Hasher => unsupported(),
            },
            Plain::Discriminant => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::Hash => {
                    Some(self.swift_type(ty, Some(span))?.member(name, Vec::new()))
                }
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hasher => unsupported(),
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
                    Witnessed::Format(_) | Witnessed::Hash | Witnessed::Hasher => unsupported(),
                }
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
                Witnessed::Format(_) | Witnessed::Hasher => unsupported(),
            },
        }
    }
}

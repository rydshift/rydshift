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
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

pub(super) mod kinds;

use kinds::Plain;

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
                Witnessed::PartialOrd | Witnessed::Ord => Some(
                    Runtime::IoError
                        .ty(Vec::new())
                        .member("ErrorKindOrd", Vec::new()),
                ),
                Witnessed::Hash => Some(
                    Runtime::IoError
                        .ty(Vec::new())
                        .member("ErrorKindHash", Vec::new()),
                ),
                Witnessed::Format(_) | Witnessed::Hasher => absent(),
            },
            Plain::NamedVariant => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => Some(
                    runtime_type(Runtime::NamedVariant, Vec::new()).member("Debug", Vec::new()),
                ),
                Witnessed::Clone | Witnessed::Copy => Some(runtime_type(
                    Runtime::Copied,
                    vec![self.swift_type(ty, Some(span))?],
                )),
                Witnessed::PartialEq => Some(runtime_type(
                    Runtime::Primitive,
                    vec![self.swift_type(ty, Some(span))?],
                )),
                // `IntErrorKind` alone of these derives `Hash`, which writes its discriminant.
                Witnessed::Hash
                    if matches!(ty.peel_references(), Type::Std(StdType::IntErrorKind, _)) =>
                {
                    Some(
                        runtime_type(Runtime::NamedVariant, Vec::new())
                            .member("IntErrorKindHash", Vec::new()),
                    )
                }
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

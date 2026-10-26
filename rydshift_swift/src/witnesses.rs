//! The witness of the impl a proof selects: the Swift type whose static functions are the
//! impl's methods. An impl of the crate's is the witness generated for it, and one of the standard
//! library's the runtime's; a generic one is at the types and the witnesses of what it is generic
//! over, which the proof's type arguments and nested proofs select.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::generics::{runtime_bound, witness_parameter};
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

/// A trait of the standard library that has a witness in the runtime.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Witnessed {
    Format(FmtTrait),
    Clone,
    Copy,
    PartialEq,
    PartialOrd,
    Ord,
}

impl Witnessed {
    fn of(trait_id: TraitId) -> Option<Witnessed> {
        match trait_id {
            TraitId::Std(StdTrait::Fmt(format)) => Some(Witnessed::Format(format)),
            TraitId::Std(StdTrait::Clone) => Some(Witnessed::Clone),
            TraitId::Std(StdTrait::Copy) => Some(Witnessed::Copy),
            TraitId::Std(StdTrait::PartialEq) => Some(Witnessed::PartialEq),
            TraitId::Std(StdTrait::PartialOrd) => Some(Witnessed::PartialOrd),
            TraitId::Std(StdTrait::Ord) => Some(Witnessed::Ord),
            TraitId::Std(_) | TraitId::User(_) => None,
        }
    }

    /// The name of the witness in the namespace of the type it is of.
    fn name(self) -> &'static str {
        match self {
            Witnessed::Format(FmtTrait::Display) => "Display",
            Witnessed::Format(FmtTrait::Debug) => "Debug",
            Witnessed::Format(FmtTrait::Octal) => "Octal",
            Witnessed::Format(FmtTrait::LowerHex) => "LowerHex",
            Witnessed::Format(FmtTrait::UpperHex) => "UpperHex",
            Witnessed::Format(FmtTrait::Binary) => "Binary",
            Witnessed::Format(FmtTrait::LowerExp) => "LowerExp",
            Witnessed::Format(FmtTrait::UpperExp) => "UpperExp",
            Witnessed::Clone => "Clone",
            Witnessed::Copy => "Copy",
            Witnessed::PartialEq => "PartialEq",
            Witnessed::PartialOrd => "PartialOrd",
            Witnessed::Ord => "Ord",
        }
    }
}

/// The runtime's declaration `runtime` as a type with `arguments`.
fn runtime_type(runtime: Runtime, arguments: Vec<SwiftType>) -> SwiftType {
    SwiftType::Named {
        path: vec![MODULE.to_owned(), runtime.as_str().to_owned()],
        arguments,
    }
}

impl SwiftCodegen<'_> {
    /// The witness of the impl `proof` selects.
    pub(crate) fn witness_type(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        match &proof.source {
            ProofSource::Local(implementation) => {
                let Some(implementation) = self.context.index.implementation(*implementation)
                else {
                    self.error(span, "rydshift: a trait impl the crate does not have");
                    return None;
                };
                self.impl_witness(implementation, &proof.type_arguments, &proof.nested, span)
            }
            // A standard iterator is stepped by its own `next`.
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                    && let Some(item) =
                        types::yielded(proof.trait_ref.self_ty.peel_references()) =>
            {
                Some(Runtime::Iterating.ty(vec![self.swift_type(&item, Some(span))?]))
            }
            ProofSource::Standard => {
                let Some(witnessed) = Witnessed::of(proof.trait_ref.trait_id) else {
                    return self.unsupported(
                        Some(span),
                        &format!(
                            "the standard library's impl of `{:?}`",
                            proof.trait_ref.trait_id
                        ),
                    );
                };
                self.standard_witness(witnessed, &proof.trait_ref.self_ty, proof, span)
            }
            ProofSource::EnclosingBound { supertraits, .. } if !supertraits.is_empty() => {
                self.unsupported(Some(span), "the impl of a supertrait a bound hands on")
            }
            ProofSource::EnclosingBound { index, .. } => {
                Some(if self.self_bound.get() == Some(*index) {
                    SwiftType::Conforming
                } else {
                    SwiftType::Named {
                        path: vec![witness_parameter(*index)],
                        arguments: Vec::new(),
                    }
                })
            }
            ProofSource::Builtin => {
                // The compiler's own `Clone` and `Copy` of a tuple are those of its fields.
                if let Some(witnessed @ (Witnessed::Clone | Witnessed::Copy)) =
                    Witnessed::of(proof.trait_ref.trait_id)
                    && matches!(proof.trait_ref.self_ty, Type::Tuple(_))
                {
                    return self.standard_witness(witnessed, &proof.trait_ref.self_ty, proof, span);
                }
                self.unsupported(
                    Some(span),
                    &format!(
                        "the compiler's own impl of `{:?}` of this type",
                        proof.trait_ref.trait_id
                    ),
                )
            }
            ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_) => {
                self.unsupported(Some(span), "an impl a generic item is handed")
            }
        }
    }

    /// The witness generated for the impl `implementation` of the crate's, at `type_arguments`
    /// and the witnesses `proofs` select for its bounds.
    pub(crate) fn impl_witness(
        &self,
        implementation: &Impl,
        type_arguments: &[Type],
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(path) = self
            .context
            .index
            .witness(self.context.krate, implementation.symbol)
        else {
            self.error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let parameters = implementation.generics.params.len();
        let bounds = implementation
            .generics
            .bounds
            .iter()
            .filter(|bound| runtime_bound(bound.trait_id))
            .count();
        let (Some(types), Some(witnesses)) =
            (type_arguments.get(..parameters), proofs.get(..bounds))
        else {
            self.error(
                span,
                "rydshift: an impl of a trait without its parameters or the proofs of its bounds",
            );
            return None;
        };
        self.refuse_handed_glue(implementation.generics.params.iter(), types, span)?;
        let mut arguments = Vec::new();
        for ty in types {
            arguments.push(self.swift_type(ty, Some(span))?);
        }
        for witness in witnesses {
            arguments.push(self.witness_type(witness, span)?);
        }
        Some(SwiftType::Named { path, arguments })
    }

    /// The witness of the impl of `witnessed` the standard library has for `ty`, whose nested
    /// proofs `proof` holds.
    fn standard_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let name = witnessed.name();
        let nested = |index: usize| -> Option<SwiftType> {
            let Some(inner) = proof.nested.get(index) else {
                self.error(
                    span,
                    "rydshift: an impl of a generic type without its parameter's",
                );
                return None;
            };
            self.witness_type(inner, span)
        };
        let unsupported = || {
            self.unsupported(
                Some(span),
                &format!("the standard library's `{name}` of this type"),
            )
        };
        let primitive =
            |runtime: Runtime| runtime_type(runtime, Vec::new()).member(name, Vec::new());
        Some(match ty {
            Type::Reference { pointee, .. } => match witnessed {
                // A reference is formatted and compared as what it refers to, by the impl its
                // own holds for that.
                Witnessed::Format(_)
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord => {
                    let referred = proof
                        .nested
                        .first()
                        .filter(|inner| inner.trait_ref.self_ty == **pointee)
                        .unwrap_or(proof);
                    return self.standard_witness(witnessed, pointee, referred, span);
                }
                // A shared reference is copied by Swift's copy of it.
                Witnessed::Clone | Witnessed::Copy => {
                    runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
                }
            },
            Type::Int(int) => SwiftType::Named {
                path: vec![MODULE.to_owned(), Runtime::Integer.as_str().to_owned()],
                arguments: vec![types::integer(*int)],
            }
            .member(name, Vec::new()),
            Type::Bool => self.primitive_witness(Runtime::Boolean, ty, witnessed, span)?,
            Type::Char => self.primitive_witness(Runtime::Char, ty, witnessed, span)?,
            Type::Str => self.primitive_witness(Runtime::Str, ty, witnessed, span)?,
            Type::Unit => self.primitive_witness(Runtime::Unit, ty, witnessed, span)?,
            Type::TraitObject(_) => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => primitive(Runtime::DynDebug),
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord => {
                    return unsupported();
                }
            },
            Type::Std(StdType::String, _) => match witnessed {
                Witnessed::PartialEq => {
                    let other = proof.trait_ref.arguments.first().map(Type::peel_references);
                    let compared = if other == Some(&Type::Str) {
                        "PartialEqStr"
                    } else {
                        "PartialEq"
                    };
                    runtime_type(Runtime::RustString, Vec::new()).member(compared, Vec::new())
                }
                Witnessed::Clone | Witnessed::Format(FmtTrait::Display | FmtTrait::Debug) => {
                    primitive(Runtime::RustString)
                }
                Witnessed::Format(_) | Witnessed::Copy | Witnessed::PartialOrd | Witnessed::Ord => {
                    return unsupported();
                }
            },
            Type::Std(StdType::Vec, _) => match witnessed {
                Witnessed::Clone | Witnessed::PartialEq | Witnessed::Format(FmtTrait::Debug) => {
                    self.swift_type(ty, Some(span))?
                        .member(sequence_witness(witnessed, proof), vec![nested(0)?])
                }
                Witnessed::Format(_) | Witnessed::Copy | Witnessed::PartialOrd | Witnessed::Ord => {
                    return unsupported();
                }
            },
            Type::Float(float) => match witnessed {
                Witnessed::Format(
                    FmtTrait::Display | FmtTrait::Debug | FmtTrait::LowerExp | FmtTrait::UpperExp,
                )
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd => Runtime::Floating
                    .ty(vec![types::float(*float)])
                    .member(name, Vec::new()),
                Witnessed::Format(_) | Witnessed::Ord => return unsupported(),
            },
            Type::Std(StdType::Result, arguments) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq => {
                    let mut parts = Vec::new();
                    for part in arguments {
                        parts.push(self.swift_type(part, Some(span))?);
                    }
                    Runtime::RustResult
                        .ty(parts)
                        .member(name, vec![nested(0)?, nested(1)?])
                }
                Witnessed::Format(_) | Witnessed::PartialOrd | Witnessed::Ord => {
                    return unsupported();
                }
            },
            Type::Slice(element) => match witnessed {
                Witnessed::Format(FmtTrait::Debug) | Witnessed::PartialEq => Runtime::Slices
                    .ty(vec![self.swift_type(element, Some(span))?])
                    .member(sequence_witness(witnessed, proof), vec![nested(0)?]),
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialOrd
                | Witnessed::Ord => return unsupported(),
            },
            Type::Array { element, .. } => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq => Runtime::Arrays
                    .ty(vec![self.swift_type(element, Some(span))?])
                    .member(sequence_witness(witnessed, proof), vec![nested(0)?]),
                Witnessed::Format(_) | Witnessed::PartialOrd | Witnessed::Ord => {
                    return unsupported();
                }
            },
            Type::Std(StdType::Option, arguments) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord => {
                    let payload = arguments
                        .iter()
                        .take(1)
                        .map(|payload| self.swift_type(payload, Some(span)));
                    Runtime::Option
                        .ty(payload.collect::<Option<_>>()?)
                        .member(name, vec![nested(0)?])
                }
                Witnessed::Format(_) => return unsupported(),
            },
            Type::Tuple(fields) if let [field] = fields.as_slice() => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq => Runtime::Tuple1
                    .ty(vec![self.swift_type(field, Some(span))?])
                    .member(name, vec![nested(0)?]),
                Witnessed::Format(_) | Witnessed::PartialOrd | Witnessed::Ord => {
                    return unsupported();
                }
            },
            Type::Tuple(fields) if fields.len() > 1 => {
                let runtime = match witnessed {
                    Witnessed::Format(FmtTrait::Debug) => Runtime::TupleDebug,
                    Witnessed::Clone => Runtime::TupleClone,
                    Witnessed::Copy => Runtime::TupleCopy,
                    Witnessed::PartialEq => Runtime::TuplePartialEq,
                    Witnessed::PartialOrd => Runtime::TuplePartialOrd,
                    Witnessed::Ord => Runtime::TupleOrd,
                    Witnessed::Format(_) => return unsupported(),
                };
                let mut witnesses = Vec::new();
                for index in 0..fields.len() {
                    witnesses.push(nested(index)?);
                }
                runtime_type(runtime, witnesses)
            }
            Type::Std(StdType::Range | StdType::RangeInclusive, bounds)
                if matches!(bounds.as_slice(), [Type::Int(_)]) =>
            {
                let range = self.swift_type(ty, Some(span))?;
                match witnessed {
                    Witnessed::Format(FmtTrait::Debug) => range.member(name, vec![nested(0)?]),
                    Witnessed::Clone => range.member(name, Vec::new()),
                    Witnessed::PartialEq if matches!(ty, Type::Std(StdType::Range, _)) => {
                        range.member(name, Vec::new())
                    }
                    Witnessed::Format(_)
                    | Witnessed::PartialEq
                    | Witnessed::Copy
                    | Witnessed::PartialOrd
                    | Witnessed::Ord => return unsupported(),
                }
            }
            Type::Std(StdType::Ordering, _) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord => primitive(Runtime::Ordering),
                Witnessed::Format(_) => return unsupported(),
            },
            Type::Never
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => return unsupported(),
        })
    }

    /// The witness of `witnessed` for the primitive `ty`, whose formatting is the runtime's
    /// `runtime`.
    fn primitive_witness(
        &self,
        runtime: Runtime,
        ty: &Type,
        witnessed: Witnessed,
        span: SpanId,
    ) -> Option<SwiftType> {
        match witnessed {
            Witnessed::Format(FmtTrait::Display | FmtTrait::Debug) => {
                Some(runtime_type(runtime, Vec::new()).member(witnessed.name(), Vec::new()))
            }
            Witnessed::Clone | Witnessed::Copy => Some(runtime_type(
                Runtime::Copied,
                vec![self.swift_type(ty, Some(span))?],
            )),
            // Swift orders scalars by their values, as Rust orders `char`s.
            Witnessed::PartialOrd | Witnessed::Ord if runtime == Runtime::Char => Some(
                runtime_type(Runtime::Ordered, vec![self.swift_type(ty, Some(span))?]),
            ),
            Witnessed::PartialOrd | Witnessed::Ord => self.unsupported(
                Some(span),
                &format!("the standard library's `{}` of this type", witnessed.name()),
            ),
            Witnessed::PartialEq => Some(runtime_type(
                Runtime::Primitive,
                vec![self.swift_type(ty, Some(span))?],
            )),
            Witnessed::Format(_) => self.unsupported(
                Some(span),
                &format!("the standard library's `{}` of this type", witnessed.name()),
            ),
        }
    }
}

/// The name of the witness of `witnessed` of a sequence: one of `PartialEq` by the shape of what
/// it is compared with, which is a vector, an array or a slice of the same shape otherwise.
fn sequence_witness(witnessed: Witnessed, proof: &Proof) -> &'static str {
    if witnessed != Witnessed::PartialEq {
        return witnessed.name();
    }
    let compared = proof.trait_ref.arguments.first().map(Type::peel_references);
    let own = proof.trait_ref.self_ty.peel_references();
    match compared {
        Some(Type::Array { .. }) if !matches!(own, Type::Array { .. }) => "PartialEqArray",
        Some(Type::Slice(_)) if !matches!(own, Type::Slice(_)) => "PartialEqSlice",
        Some(Type::Std(StdType::Vec, _)) if !matches!(own, Type::Std(StdType::Vec, _)) => {
            "PartialEqVec"
        }
        Some(_) | None => "PartialEq",
    }
}

//! The witness of the impl a proof selects: the Swift type whose static functions are the
//! impl's methods. An impl of the crate's is its namespace; one of the standard library's is
//! the runtime's, a generic one at the witnesses of what it is generic over, which the proof's
//! nested proofs select.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::ModuleCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

/// A trait of the standard library that has a witness in the runtime.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Witnessed {
    Format(FmtTrait),
    Clone,
    PartialEq,
}

impl Witnessed {
    fn of(trait_id: TraitId) -> Option<Witnessed> {
        match trait_id {
            TraitId::Std(StdTrait::Fmt(format)) => Some(Witnessed::Format(format)),
            TraitId::Std(StdTrait::Clone) => Some(Witnessed::Clone),
            TraitId::Std(StdTrait::PartialEq) => Some(Witnessed::PartialEq),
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
            Witnessed::PartialEq => "PartialEq",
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

impl ModuleCodegen<'_> {
    /// The witness of the impl `proof` selects.
    pub(crate) fn witness_type(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        match &proof.source {
            ProofSource::Local(implementation) => {
                let Some(path) = self
                    .context
                    .index
                    .witness(self.context.krate, *implementation)
                else {
                    self.error(span, "rydshift: a trait impl the crate does not have");
                    return None;
                };
                Some(SwiftType::Named {
                    path,
                    arguments: Vec::new(),
                })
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
            ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_) => {
                self.unsupported(Some(span), "an impl a generic item is handed")
            }
        }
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
                // A reference is formatted and compared as what it refers to.
                Witnessed::Format(_) | Witnessed::PartialEq => {
                    return self.standard_witness(witnessed, pointee, proof, span);
                }
                // A shared reference is cloned by Swift's copy of it.
                Witnessed::Clone => {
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
                Witnessed::Format(_) | Witnessed::Clone | Witnessed::PartialEq => {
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
                Witnessed::Format(_) => return unsupported(),
            },
            Type::Std(StdType::Vec, _) => match witnessed {
                Witnessed::Clone | Witnessed::PartialEq | Witnessed::Format(FmtTrait::Debug) => {
                    self.swift_type(ty, Some(span))?
                        .member(name, vec![nested(0)?])
                }
                Witnessed::Format(_) => return unsupported(),
            },
            Type::Never
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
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
            Witnessed::Clone => Some(runtime_type(
                Runtime::Copied,
                vec![self.swift_type(ty, Some(span))?],
            )),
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

//! What a `dyn Error` gives as its source and its deprecated description and cause, and the
//! `Box<dyn Error>` the standard library's `From` makes of an error or of text.

use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type, Tys};

use super::ErrorMethod;
use super::made::{Made, Making, Pointer, shared_receiver};
use super::standard::Principal;
use super::standard_kinds::Standard;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::dyn_witness::DynWitness;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// How a method of `Error` of an error is reached, by the impl that selects it.
enum Reached {
    /// A trait object's, which the object was made with.
    Object,
    /// A trait object's of a trait of the crate's, whose protocol gives it.
    UserObject,
    /// The impl's own, of its witness, or a default its witness gives.
    Witness(SwiftType),
    /// The trait's default, which an impl that writes none of the methods it stands on keeps:
    /// no source, the deprecated description's text, and as the cause the source, the impl's
    /// own where it writes one.
    Default { source: Option<SwiftType> },
}

/// `dyn Error`.
pub(super) fn error_object() -> Type {
    Type::TraitObject(Box::new(TraitObject {
        trait_id: TraitId::Std(StdTrait::Error),
        arguments: Vec::new(),
        associated: Vec::new(),
    }))
}

/// Whether `ty` is `Box<dyn Error>`, which the standard library's `From` makes of an error and
/// of text.
pub(crate) fn boxes_error(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::Box, held) if held.first() == Some(&error_object()))
}

/// Whether `ty` is an error of the standard library's that keeps the trait's default `source`.
pub(crate) fn sourceless(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(
            StdType::PoisonError
                | StdType::TryLockError
                | StdType::Utf8Error
                | StdType::FromUtf8Error
                | StdType::ParseIntError
                | StdType::BorrowError
                | StdType::BorrowMutError
                | StdType::ParseFloatError
                | StdType::ParseBoolError
                | StdType::ParseCharError
                | StdType::DecodeUtf16Error
                | StdType::CharTryFromError
                | StdType::TryFromSliceError
                | StdType::TryFromCharError
                | StdType::TryFromIntError
                | StdType::FmtError
                | StdType::SystemTimeError
                | StdType::AccessError
                | StdType::SendError
                | StdType::TrySendError
                | StdType::RecvError
                | StdType::TryRecvError
                | StdType::RecvTimeoutError
                | StdType::AddrParseError
                | StdType::TryReserveError
                | StdType::IntoInnerError
                | StdType::WriterPanicked,
            _
        )
    )
}

/// The proof among `proofs`, or nested in one, that `ty` is an error.
pub(super) fn error_proof<'proof>(proofs: &'proof [Proof], ty: &Type) -> Option<&'proof Proof> {
    proofs.iter().find_map(|proof| {
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Error)
            && proof.trait_ref.self_ty == *ty
        {
            Some(proof)
        } else {
            error_proof(&proof.nested, ty)
        }
    })
}

/// The layout site of the error of `ty` the proof among `proofs` of `From` of it for a box of an
/// error carries, there or inside an `Into` that stands on it.
pub(super) fn boxed_error_layout(proofs: &[Proof], ty: &Type) -> Option<LayoutSite> {
    proofs.iter().find_map(|proof| {
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::From)
            && proof.trait_ref.types().next() == Some(ty)
            && let Some(site) = proof.layouts
        {
            Some(site)
        } else {
            boxed_error_layout(&proof.nested, ty)
        }
    })
}

/// What `method` gives by the trait's default where the impl writes no source: no error, as Swift
/// infers no type of `nil`, or the deprecated description's text.
fn defaulted(method: ErrorMethod) -> SwiftExpression {
    match method {
        ErrorMethod::Source | ErrorMethod::Cause => SwiftExpression::Typed {
            literal: Literal::Nil,
            ty: method.output(),
        },
        ErrorMethod::Description => Runtime::Dyn(DynWitness::Error)
            .value()
            .member("deprecatedDescription"),
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// Whether the impl `symbol`, of `Error`, writes its own `method`.
    fn writes(&self, symbol: SymbolId, method: ErrorMethod, span: SpanId) -> Option<bool> {
        let Some(implementation) = self.module.context.index.implementation(symbol) else {
            self.module
                .error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        Some(implementation.functions.iter().any(|function| {
            self.module
                .symbol_name(function.symbol)
                .is_some_and(|name| name == method.method())
        }))
    }

    /// How `method` of the error `proof` is of is reached.
    fn reached(&self, proof: &Proof, method: ErrorMethod, span: SpanId) -> Option<Reached> {
        match &proof.source {
            ProofSource::Vtable { .. }
                if matches!(
                    &proof.trait_ref.self_ty,
                    Type::TraitObject(object) if matches!(object.trait_id, TraitId::User(_))
                ) =>
            {
                Some(Reached::UserObject)
            }
            ProofSource::Vtable { .. } => Some(Reached::Object),
            ProofSource::Local(symbol) => {
                if self.writes(*symbol, method, span)? {
                    return Some(Reached::Witness(self.module.witness_type(proof, span)?));
                }
                let source = if self.writes(*symbol, ErrorMethod::Source, span)? {
                    Some(self.module.witness_type(proof, span)?)
                } else {
                    None
                };
                Some(Reached::Default { source })
            }
            ProofSource::Standard
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. } => {
                Some(Reached::Witness(self.module.witness_type(proof, span)?))
            }
            ProofSource::Builtin
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => {
                self.module.error(
                    span,
                    "rydshift: an Error proof has a source that cannot implement Error",
                );
                None
            }
        }
    }

    /// What `method` gives of `value`, the error `proof` is of, as `reached` reaches it: of a
    /// trait object of a trait of the crate's, `value` is the object itself.
    fn reached_method(
        method: ErrorMethod,
        reached: Reached,
        value: SwiftExpression,
    ) -> SwiftExpression {
        match reached {
            Reached::Object => value.member(method.method()).call(Vec::new()).tried(),
            Reached::UserObject => value.member(method.requirement()).call(Vec::new()).tried(),
            Reached::Witness(witness) => SwiftExpression::TypeName(witness)
                .member(method.method())
                .call(vec![value])
                .tried(),
            Reached::Default {
                source: Some(witness),
            } if method == ErrorMethod::Cause => SwiftExpression::TypeName(witness)
                .member(ErrorMethod::Source.method())
                .call(vec![value])
                .tried(),
            Reached::Default { .. } => defaulted(method),
        }
    }

    /// The closures of a `dyn Error` that give the source, description and cause of the value
    /// `made` is over, by the impl `proof` selects.
    pub(super) fn error_closures(
        &self,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        ErrorMethod::ALL
            .into_iter()
            .map(|method| {
                let reached = self.reached(proof, method, span)?;
                let given = Self::reached_method(method, reached, shared_receiver(made));
                Some(SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: method.output(),
                    body: vec![Statement::Return(Some(given))],
                })
            })
            .collect()
    }

    /// A call of `method` of `Error`, by the impl its proof selects.
    pub(crate) fn error_call(
        &mut self,
        method: ErrorMethod,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = call.proofs.first() else {
            self.module.error(
                span,
                "rydshift: a call of a method of `Error` without its impl",
            );
            return None;
        };
        self.error_method(method, proof, arguments, span, out)
    }

    /// `method` of `Error` of the error `arguments` holds, by the impl `proof` selects: a trait
    /// object's, the impl's own where it writes one, and the trait's default otherwise, as each
    /// error of the standard library's the runtime has gives.
    pub(crate) fn error_method(
        &mut self,
        method: ErrorMethod,
        proof: &Proof,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let [receiver] = arguments else {
            self.module.error(
                span,
                "rydshift: a call of a method of `Error` with other than its receiver",
            );
            return None;
        };
        let reached = self.reached(proof, method, span)?;
        let value = self.value(receiver, out)?;
        let reads_nothing = match &reached {
            Reached::Default { source: Some(_) } => method != ErrorMethod::Cause,
            Reached::Default { source: None } => true,
            Reached::Object | Reached::UserObject | Reached::Witness(_) => false,
        };
        // A default that reads nothing of the value still evaluates it.
        if reads_nothing {
            out.push(Statement::Assign {
                target: SwiftExpression::name("_"),
                value,
            });
            return Some(defaulted(method));
        }
        let value = if let Reached::UserObject = reached {
            self.object_base(Some(&receiver.ty), value, span)?
        } else {
            value
        };
        Some(Self::reached_method(method, reached, value))
    }

    /// `value`, of `source`, as the `Box<dyn Error>` the standard library's `From` makes of it:
    /// a box of the standard library's error of text, which writes the text, or of the object of
    /// an error's impl among `proofs`, which owns the error and drops it as it drops.
    pub(crate) fn boxed_error(
        &mut self,
        value: SwiftExpression,
        source: &Type,
        proofs: &[Proof],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let target = Type::Std(StdType::Box, Tys::new(vec![error_object()]));
        let borrowed = matches!(
            source,
            Type::Reference { mutable: false, pointee } if **pointee == Type::Str
        );
        let cow =
            matches!(source, Type::Std(StdType::Cow, held) if held.first() == Some(&Type::Str));
        if borrowed || cow || matches!(source, Type::Std(StdType::String, _)) {
            // A `Cow` gives up the string it owns, or a copy of the text it borrows.
            let text = if borrowed {
                Runtime::RustString.value().call(vec![value])
            } else if cow {
                value.member("intoString").call(Vec::new())
            } else {
                value
            };
            let error = Runtime::Dyn(DynWitness::Error)
                .value()
                .member("text")
                .call(vec![text]);
            return Some(SwiftExpression::TypeName(self.ty(&target, span)?).call(vec![error]));
        }
        let Some(proof) = error_proof(proofs, source) else {
            self.module.error(
                span,
                "rydshift: a `Box<dyn Error>` conversion without its `Error` proof",
            );
            return None;
        };
        // The layout of the error, which the conversion's proof carries and the object keeps.
        let Some(site) = boxed_error_layout(proofs, source) else {
            self.module.error(
                span,
                "rydshift: a `Box<dyn Error>` conversion without the layout of the error it boxes",
            );
            return None;
        };
        let layout = self.module.held_layout(site, span)?;
        if let Some(identity) = self.payload_identity(source) {
            return self.payload_error(value, source, identity, proof, layout, span);
        }
        let boxed = Type::Std(StdType::Box, Tys::new(vec![source.clone()]));
        let making = Making {
            pointer: Pointer::Boxed,
            pointer_type: &boxed,
            concrete: source,
            owned: Some(source),
            layout,
            value: SwiftExpression::TypeName(self.ty(&boxed, span)?).call(vec![value]),
            address: None,
        };
        self.made_trait_object(
            Principal::Standard(Standard::Error),
            proof,
            making,
            &target,
            span,
            out,
        )
    }
}

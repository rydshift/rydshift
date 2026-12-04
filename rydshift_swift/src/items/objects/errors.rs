//! What a `dyn Error` gives as its source, and the `Box<dyn Error>` the standard library's
//! `From` makes of an error or of text.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use super::ERROR_SOURCE;
use super::made::{Made, Making, Pointer, shared_receiver};
use super::standard::Principal;
use super::standard_kinds::Standard;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// How `Error::source` of an error is reached, by the impl that selects it.
enum Sourced {
    /// A trait object's, which the object was made with.
    Object,
    /// A trait object's of a trait of the crate's, whose protocol gives it.
    UserObject,
    /// The impl's own `source`, of its witness.
    Witness(SwiftType),
    /// The trait's default, which gives none.
    Nothing,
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
fn error_proof<'proof>(proofs: &'proof [Proof], ty: &Type) -> Option<&'proof Proof> {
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
fn boxed_error_layout(proofs: &[Proof], ty: &Type) -> Option<LayoutSite> {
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

/// What `source` gives where it gives none: an optional of `dyn Error`, typed, as Swift infers no
/// type of `nil`.
fn no_source() -> SwiftExpression {
    SwiftExpression::Typed {
        literal: Literal::Nil,
        ty: source_type(),
    }
}

/// The Swift type of what `source` gives: `Option<&dyn Error>`.
fn source_type() -> SwiftType {
    SwiftType::Named {
        path: vec!["Swift".to_owned(), "Optional".to_owned()],
        arguments: vec![Runtime::DynError.ty(Vec::new())],
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// Whether the impl `symbol`, of `Error`, writes its own `source`.
    fn writes_source(&self, symbol: SymbolId, span: SpanId) -> Option<bool> {
        let Some(implementation) = self.module.context.index.implementation(symbol) else {
            self.module
                .error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        Some(implementation.functions.iter().any(|function| {
            self.module
                .symbol_name(function.symbol)
                .is_some_and(|name| name == "source")
        }))
    }

    /// How `Error::source` of the error `proof` is of is reached.
    fn sourced(&self, proof: &Proof, span: SpanId) -> Option<Sourced> {
        match &proof.source {
            ProofSource::Vtable { .. }
                if matches!(
                    &proof.trait_ref.self_ty,
                    Type::TraitObject(object) if matches!(object.trait_id, TraitId::User(_))
                ) =>
            {
                Some(Sourced::UserObject)
            }
            ProofSource::Vtable { .. } => Some(Sourced::Object),
            ProofSource::Local(symbol) => Some(if self.writes_source(*symbol, span)? {
                Sourced::Witness(self.module.witness_type(proof, span)?)
            } else {
                Sourced::Nothing
            }),
            ProofSource::Standard
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. } => {
                Some(Sourced::Witness(self.module.witness_type(proof, span)?))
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

    /// The closure of a `dyn Error` that gives the source of the value `made` is over, by the
    /// impl `proof` selects.
    pub(super) fn source_closure(
        &self,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let given = match self.sourced(proof, span)? {
            Sourced::Object => shared_receiver(made)
                .member("source")
                .call(Vec::new())
                .tried(),
            Sourced::UserObject => shared_receiver(made)
                .member(ERROR_SOURCE)
                .call(Vec::new())
                .tried(),
            Sourced::Witness(witness) => SwiftExpression::TypeName(witness)
                .member("source")
                .call(vec![shared_receiver(made)])
                .tried(),
            Sourced::Nothing => no_source(),
        };
        Some(SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: source_type(),
            body: vec![Statement::Return(Some(given))],
        })
    }

    /// `Error::source` of the error `arguments` holds, by the impl `proof` selects: a trait
    /// object's, the impl's own where it writes one, and none otherwise, as the trait's default
    /// and each error of the standard library's the runtime has give.
    pub(crate) fn error_source(
        &mut self,
        proof: &Proof,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let [receiver] = arguments else {
            self.module.error(
                span,
                "rydshift: a call of `Error::source` with other than its receiver",
            );
            return None;
        };
        let sourced = self.sourced(proof, span)?;
        let value = self.value(receiver, out)?;
        Some(match sourced {
            Sourced::Object => value.member("source").call(Vec::new()).tried(),
            Sourced::UserObject => self
                .object_base(Some(&receiver.ty), value, span)?
                .member(ERROR_SOURCE)
                .call(Vec::new())
                .tried(),
            Sourced::Witness(witness) => SwiftExpression::TypeName(witness)
                .member("source")
                .call(vec![value])
                .tried(),
            Sourced::Nothing => {
                out.push(Statement::Assign {
                    target: SwiftExpression::name("_"),
                    value,
                });
                no_source()
            }
        })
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
        let target = Type::Std(StdType::Box, vec![error_object()]);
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
            let error = Runtime::DynError.value().member("text").call(vec![text]);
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
        let layout =
            SwiftExpression::TypeName(self.module.handed_layout_kind(site, span)?).member("rust");
        if let Some(identity) = self.payload_identity(source) {
            return self.payload_error(value, source, identity, proof, layout, span);
        }
        let boxed = Type::Std(StdType::Box, vec![source.clone()]);
        let making = Making {
            pointer: Pointer::Boxed,
            pointer_type: &boxed,
            concrete: source,
            owned: Some(source),
            layout: Some(layout),
            value: SwiftExpression::TypeName(self.ty(&boxed, span)?).call(vec![value]),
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

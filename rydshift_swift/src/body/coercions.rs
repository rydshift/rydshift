//! Coercions, and `?`.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, TryType};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use crate::items::objects::errors::boxes_error;
use crate::items::objects::object_behind;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types::runtime_future_output;

/// Whether `proof` is of `From<T> for T`, which gives its value back.
fn identity(proof: &Proof) -> bool {
    matches!(proof.source, ProofSource::Standard)
        && proof.trait_ref.arguments.first() == Some(&proof.trait_ref.self_ty)
}

/// How `?` converts the error it returns.
enum Converted<'proof> {
    /// It returns the error as it is.
    Kept,
    /// By the `From::from` of the crate's impl, of this witness.
    Witness(SwiftType),
    /// Into a `Box<dyn Error>`, from the error type `source`, by the standard library's `From`,
    /// whose proof is `proof`.
    BoxedError {
        source: &'proof Type,
        proof: &'proof Proof,
    },
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn coerce(
        &mut self,
        kind: &'ir CoercionKind,
        operand: &'ir Expression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match kind {
            CoercionKind::TraitObject {
                trait_id: TraitId::Std(StdTrait::Future),
                proof,
                ..
            } => self.future_object(operand, proof, ty, span, out),
            CoercionKind::TraitObject {
                trait_id:
                    TraitId::Std(
                        StdTrait::Iterator
                        | StdTrait::DoubleEndedIterator
                        | StdTrait::ExactSizeIterator,
                    ),
                proof,
                ..
            } => self.iterator_object(operand, proof, ty, span, out),
            CoercionKind::TraitObject { proof, owned, .. } => {
                self.trait_object(operand, proof, owned.as_ref(), ty, span, out)
            }
            CoercionKind::TraitObjectUpcast { proof } => {
                self.upcast_object(operand, proof, ty, span, out)
            }
            // An object of the same trait with other auto traits is the same object.
            CoercionKind::Unsize
                if let (Some(source), Some(target)) =
                    (object_behind(&operand.ty), object_behind(ty))
                    && source == target =>
            {
                self.value(operand, out)
            }
            // A shared borrow of an array as a slice is a view of all of it.
            CoercionKind::Unsize
                if matches!(
                    &operand.ty,
                    Type::Reference { mutable: false, pointee } if matches!(**pointee, Type::Array { .. })
                ) =>
            {
                let array = self.value(operand, out)?;
                Some(SwiftExpression::Whole(Box::new(array)))
            }
            // A mutable borrow of an array as a slice is a window of all of it.
            CoercionKind::Unsize
                if let Type::Reference {
                    mutable: true,
                    pointee,
                } = &operand.ty
                    && matches!(**pointee, Type::Array { .. }) =>
            {
                let array = self.value(operand, out)?;
                self.mutable_slice(array, pointee, span)
            }
            CoercionKind::FunctionTraitObject => self.function_object(operand, ty, span, out),
            CoercionKind::IntoIterator { proof } => {
                let value = self.value(operand, out)?;
                self.coerced_iterable(value, &operand.ty, ty, proof, span)
            }
            CoercionKind::Unsize
            | CoercionKind::ReifyFunctionPointer
            | CoercionKind::ClosureFunctionPointer
            | CoercionKind::UnsafeFunctionPointer
            | CoercionKind::RangeBounds { .. } => {
                self.module.unsupported(Some(span), "this coercion")
            }
        }
    }

    /// A box of a future, pinned or not, as one of a `dyn Future`, which is the runtime's future of
    /// what it gives: one of an async body or of what Swift awaits is one already, and one of the
    /// crate's moves out of its box into the runtime's future of it, in a box of its own.
    fn future_object(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let unpinned = if let Type::Std(StdType::Pin, arguments) = &operand.ty {
            arguments.first()
        } else {
            Some(&operand.ty)
        };
        let Some(Type::Std(StdType::Box, held)) = unpinned else {
            return self
                .module
                .unsupported(Some(span), "a `dyn Future` of other than a box");
        };
        let Some(future) = held.first() else {
            self.module.error(span, "rydshift: a box of nothing");
            return None;
        };
        let value = self.value(operand, out)?;
        if runtime_future_output(future).is_some() {
            return Some(value);
        }
        let polled = self.future_argument(
            value.member("value"),
            future,
            std::slice::from_ref(proof),
            span,
        )?;
        Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![polled]))
    }

    /// A box of, or a shared reference to, a function value as one of a `dyn Fn…`: the runtime's
    /// `Owning`, which a closure owning a value with glue is already, and a function or a closure
    /// that owns nothing is with nothing to drop. A box's value moves into the new box.
    fn function_object(
        &mut self,
        operand: &'ir Expression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let value = self.value(operand, out)?;
        let (held, function) = match (&operand.ty, ty) {
            // A box of a function is its `Owning` already.
            (Type::Std(StdType::Box, _), Type::Std(StdType::Box, _)) => return Some(value),
            (
                Type::Reference {
                    mutable: false,
                    pointee,
                },
                Type::Reference { mutable: false, .. },
            ) => (Some(&**pointee), value),
            // A `&mut` of a function is its place, which the reference reads as an `Owning`.
            (
                Type::Reference {
                    mutable: true,
                    pointee,
                },
                Type::Reference {
                    mutable: true,
                    pointee: target,
                },
            ) => {
                if matches!(&**pointee, Type::Function { captures, .. } if self.module.owns(captures))
                {
                    return Some(value);
                }
                let held = self.fresh("function");
                let source = self.ty(pointee, span)?;
                return Some(Runtime::MutRef.value().member("unsized").call(vec![
                    value,
                    SwiftExpression::Closure {
                        params: vec![(held.clone(), source)],
                        throws: None,
                        output: self.ty(target, span)?,
                        body: vec![Statement::Return(Some(crate::runtime::owning_of(
                            SwiftExpression::Name(held),
                        )))],
                    },
                ]));
            }
            _ => {
                return self
                    .module
                    .unsupported(Some(span), "this coercion to a `dyn Fn`");
            }
        };
        let owning =
            matches!(held, Some(Type::Function { captures, .. }) if self.module.owns(captures));
        let object = if owning {
            function
        } else {
            crate::runtime::owning_of(function)
        };
        Some(object)
    }

    /// `operand?`: the value an `Ok` or a `Some` holds, after a `return` of the failure.
    pub(crate) fn try_value(
        &mut self,
        operand: &'ir Expression,
        returns: TryType,
        conversion: Option<&Proof>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // The error is converted by `From::from` of the impl the proof selects: the crate's, or
        // the standard library's that boxes an error or text as a `dyn Error`.
        let converted = match conversion {
            Some(proof) if identity(proof) => Converted::Kept,
            Some(proof) if matches!(proof.source, ProofSource::Local(_)) => {
                Converted::Witness(self.module.witness_type(proof, span)?)
            }
            Some(proof)
                if matches!(proof.source, ProofSource::Standard)
                    && boxes_error(&proof.trait_ref.self_ty)
                    && let Some(source) = proof.trait_ref.arguments.first() =>
            {
                Converted::BoxedError { source, proof }
            }
            Some(_) => {
                return self
                    .module
                    .unsupported(Some(span), "`?` that converts the error");
            }
            None => Converted::Kept,
        };
        let value = self.value(operand, out)?;
        let tried = self.spill_typed(value, &operand.ty, span, out)?;
        match returns {
            TryType::Result => {
                let mut then = Vec::new();
                let failure = tried.clone().member("errValue");
                let failure = match converted {
                    Converted::Kept => failure,
                    Converted::Witness(witness) => SwiftExpression::TypeName(witness)
                        .member("from")
                        .call(vec![failure])
                        .tried(),
                    Converted::BoxedError { source, proof } => self.boxed_error(
                        failure,
                        source,
                        std::slice::from_ref(proof),
                        span,
                        &mut then,
                    )?,
                };
                self.returning_settled(
                    SwiftExpression::Implicit("err".to_owned()).call(vec![failure]),
                    &mut then,
                )?;
                out.push(Statement::If {
                    condition: SwiftExpression::Prefix {
                        operator: "!",
                        operand: Box::new(tried.clone().member("isOk")),
                    },
                    then,
                    otherwise: None,
                });
                Some(tried.member("okValue"))
            }
            TryType::Option => {
                let mut then = Vec::new();
                self.returning_settled(SwiftExpression::Literal(Literal::Nil), &mut then)?;
                out.push(Statement::If {
                    condition: SwiftExpression::Binary {
                        operator: "==",
                        lhs: Box::new(tried.clone()),
                        rhs: Box::new(SwiftExpression::Literal(Literal::Nil)),
                    },
                    then,
                    otherwise: None,
                });
                Some(SwiftExpression::Forced(Box::new(tried)))
            }
            TryType::PollResult | TryType::PollOptionResult => {
                self.module.unsupported(Some(span), "`?` of a `Poll`")
            }
        }
    }
}

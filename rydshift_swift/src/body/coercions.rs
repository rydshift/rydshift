//! Coercions, and `?`.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, TryType};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};

/// `function`, which owns nothing, as the runtime's `Owning` of a `dyn Fn…`, with nothing to drop.
fn owning_of(function: SwiftExpression) -> SwiftExpression {
    Runtime::Owning.value().call_with(vec![
        Argument {
            label: None,
            value: function,
        },
        Argument {
            label: Some("drop".to_owned()),
            value: SwiftExpression::Literal(Literal::Nil),
        },
    ])
}

/// Whether `proof` is of `From<T> for T`, which gives its value back.
fn identity(proof: &Proof) -> bool {
    matches!(proof.source, ProofSource::Standard)
        && proof.trait_ref.arguments.first() == Some(&proof.trait_ref.self_ty)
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
                trait_id: TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)),
                proof,
                ..
            } => {
                let witness = self.witness(proof, span)?;
                let value = self.value(operand, out)?;
                let ty = &proof.trait_ref.self_ty;
                self.written_by(Runtime::DynDebug, &witness, value, ty, span, out)
            }
            CoercionKind::TraitObject { .. } => self
                .module
                .unsupported(Some(span), "a trait object of this trait"),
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
            CoercionKind::FunctionTraitObject => self.function_object(operand, ty, span, out),
            CoercionKind::Unsize
            | CoercionKind::ReifyFunctionPointer
            | CoercionKind::ClosureFunctionPointer
            | CoercionKind::UnsafeFunctionPointer
            | CoercionKind::TraitObjectUpcast { .. }
            | CoercionKind::IntoIterator { .. }
            | CoercionKind::RangeBounds { .. } => {
                self.module.unsupported(Some(span), "this coercion")
            }
        }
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
            (Type::Std(StdType::Box, from), Type::Std(StdType::Box, _)) => {
                (from.first(), value.member("value"))
            }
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
                        body: vec![Statement::Return(Some(owning_of(SwiftExpression::Name(
                            held,
                        ))))],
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
            owning_of(function)
        };
        Some(match ty {
            Type::Std(StdType::Box, _) => Runtime::Box.value().call(vec![object]),
            _ => object,
        })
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
        if conversion.is_some_and(|proof| !identity(proof)) {
            return self
                .module
                .unsupported(Some(span), "`?` that converts the error");
        }
        let value = self.value(operand, out)?;
        let tried = self.spill_typed(value, &operand.ty, span, out)?;
        match returns {
            TryType::Result => {
                let mut then = Vec::new();
                self.returning_settled(
                    SwiftExpression::Implicit("err".to_owned())
                        .call(vec![tried.clone().member("errValue")]),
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

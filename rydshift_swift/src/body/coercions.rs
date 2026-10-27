//! Coercions, and `?`.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, TryType};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};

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
            CoercionKind::Unsize
            | CoercionKind::ReifyFunctionPointer
            | CoercionKind::ClosureFunctionPointer
            | CoercionKind::UnsafeFunctionPointer
            | CoercionKind::FunctionTraitObject
            | CoercionKind::TraitObjectUpcast { .. }
            | CoercionKind::IntoIterator { .. }
            | CoercionKind::RangeBounds { .. } => {
                self.module.unsupported(Some(span), "this coercion")
            }
        }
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

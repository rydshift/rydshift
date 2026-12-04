//! What an iterator method is handed beside its iterator: the drops of the keys it compares,
//! and the witnesses and cleanup of what it gathers into.

use super::receivers::{iterable_item, trait_proof, trait_proof_for};
use crate::body::Lowering;
use crate::calls::proof_of;
use crate::swift::{Expression as SwiftExpression, Literal};
use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

impl Lowering<'_, '_> {
    /// The drop of each key a choice or a check by a key makes, which `by`, the trait it compares
    /// keys by, is proven of: `None` within where keys have no glue.
    pub(super) fn key_drop(
        &self,
        call: &Call,
        by: StdTrait,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let Some(proof) = proof_of(&call.proofs, by) else {
            self.module.error(
                span,
                "rydshift: an iterator method without the impl it handles its items by",
            );
            return None;
        };
        self.glue_drop(&proof.trait_ref.self_ty, span)
    }

    /// The `Default` and `Extend` witnesses and cleanup of non-vector `partition` and `unzip`
    /// outputs, in the order the runtime method takes them.
    pub(super) fn generic_gathering_handed(
        &self,
        function: IterFunction,
        call: &Call,
        output: &Type,
        receiver: &Type,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        let Type::Tuple(outputs) = output else {
            self.module.error(
                span,
                "rydshift: a gathering iterator method without two outputs",
            );
            return None;
        };
        let [left, right] = outputs.as_slice() else {
            self.module.error(
                span,
                "rydshift: a gathering iterator method without two outputs",
            );
            return None;
        };
        // What each output takes: the receiver's item, or its part, or, of an iterator of the
        // program's, what the output's `Extend` proof takes.
        let extended_item = |ty: &Type| {
            call.proofs
                .iter()
                .find(|proof| {
                    proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend)
                        && proof.trait_ref.self_ty == *ty
                })
                .and_then(|proof| proof.trait_ref.types().next())
                .cloned()
        };
        let items: [Type; 2] = match iterable_item(receiver) {
            Some(item) if function == IterFunction::Partition => [item.clone(), item],
            Some(Type::Tuple(parts)) => {
                let [left_item, right_item] = parts.as_slice() else {
                    self.module
                        .error(span, "rydshift: an unzip without a pair item");
                    return None;
                };
                [left_item.clone(), right_item.clone()]
            }
            Some(_) => {
                self.module
                    .error(span, "rydshift: an unzip without a pair item");
                return None;
            }
            None => {
                let (Some(left_item), Some(right_item)) =
                    (extended_item(left), extended_item(right))
                else {
                    self.module.error(
                        span,
                        "rydshift: a gathering output without its `Extend` impl",
                    );
                    return None;
                };
                [left_item, right_item]
            }
        };
        let witnesses = |ty: &Type, extended: &Type| -> Option<[SwiftExpression; 2]> {
            let Some(making) = trait_proof(&call.proofs, StdTrait::Default, ty) else {
                self.module.error(
                    span,
                    "rydshift: a gathering output without its `Default` impl",
                );
                return None;
            };
            let Some(extending) = trait_proof_for(&call.proofs, StdTrait::Extend, ty, extended)
            else {
                self.module.error(
                    span,
                    "rydshift: a gathering output without its `Extend` impl",
                );
                return None;
            };
            Some([
                SwiftExpression::Metatype(self.module.witness_type(making, span)?),
                SwiftExpression::Metatype(self.module.witness_type(extending, span)?),
            ])
        };
        let [left_item, right_item] = &items;
        let [left_making, left_extending] = witnesses(left, left_item)?;
        let [right_making, right_extending] = witnesses(right, right_item)?;
        let nil = || SwiftExpression::Literal(Literal::Nil);
        let dropping = |ty: &Type| -> Option<SwiftExpression> {
            Some(self.glue_drop(ty, span)?.unwrap_or_else(nil))
        };
        if function == IterFunction::Partition {
            Some(vec![left_making, left_extending, dropping(left)?])
        } else {
            Some(vec![
                left_making,
                left_extending,
                right_making,
                right_extending,
                dropping(left)?,
                dropping(right)?,
                dropping(left_item)?,
                dropping(right_item)?,
            ])
        }
    }
}

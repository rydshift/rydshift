//! `Vec::dedup` and `Vec::dedup_by_key`, which compare by the `PartialEq` their call proves.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Literal};
use crate::types::changed_in_place;

/// What a dedup is handed: which one it is, the vector, the rest of its operands, and the drop
/// of an element, where the elements have glue.
pub(super) struct Deduping {
    pub(super) function: VecFunction,
    pub(super) vector: SwiftExpression,
    pub(super) handed: Vec<SwiftExpression>,
    pub(super) element_drop: Option<SwiftExpression>,
}

impl<'ir> Lowering<'ir, '_> {
    /// The dedup of `deduping`, a call of `dedup` or `dedup_by_key` on `arguments`.
    pub(super) fn deduped(
        &mut self,
        deduping: Deduping,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Deduping {
            function,
            vector,
            mut handed,
            element_drop,
        } = deduping;
        // A `&mut` of an object of the runtime's is the object itself.
        let objects = arguments.first().is_some_and(|vector| {
            matches!(vector.ty.peel_references(), Type::Std(StdType::Vec, elements)
                if elements.first().is_some_and(changed_in_place))
        });
        let Some(proof) = call
            .proofs
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq))
        else {
            self.module.error(
                span,
                "rydshift: a dedup without the `PartialEq` it compares by",
            );
            return None;
        };
        let witness = self.module.witness_type(proof, span)?;
        let method = if function == VecFunction::Dedup {
            "dedup"
        } else if objects {
            "dedupByKeyValue"
        } else {
            "dedupByKey"
        };
        // The keys `dedup_by_key` makes are dropped as Rust's temporaries are.
        let key_drop = match arguments.get(1).map(|keyer| &keyer.ty) {
            Some(Type::Function { output, .. }) if function == VecFunction::DedupByKey => {
                self.glue_drop(output, span)?
            }
            Some(_) | None => None,
        };
        handed.push(SwiftExpression::Metatype(witness));
        match (element_drop, key_drop) {
            (dropping, Some(dropping_key)) => {
                handed.push(dropping.unwrap_or(SwiftExpression::Literal(Literal::Nil)));
                handed.push(dropping_key);
            }
            (dropping, None) => handed.extend(dropping),
        }
        Some(vector.member(method).call(handed).tried())
    }
}

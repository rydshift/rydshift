//! What the standard library takes as `impl IntoIterator` of a type of the crate's, or of one a
//! bound hands in: made an iterator by the `into_iter` of its impl, stepped by the impl of
//! `Iterator` its witness names.

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{StdAssociatedType, Type};

use super::receivers::trait_proof;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;
use crate::types::yielded;
use crate::witnesses::associated::associated_bound_member;

/// Whether `proof` is an impl of the crate's or one a bound hands in, which the witness of makes
/// the iterator.
fn witnessed(proof: &Proof) -> bool {
    matches!(
        proof.source,
        ProofSource::Local(_)
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
    )
}

impl Lowering<'_, '_> {
    /// `value`, of `ty`, which the standard library takes as `impl IntoIterator`, made the
    /// iterator of the runtime's `iterator` by the `into_iter` of the impl `proof` selects: one a
    /// bound hands in or the crate writes is the witness's, stepped by the impl of `Iterator` it
    /// names and dropped as the iterator of the runtime's drops.
    pub(crate) fn coerced_iterable(
        &self,
        value: SwiftExpression,
        ty: &Type,
        iterator: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !witnessed(proof) {
            return self.iterator_of(value, ty, std::slice::from_ref(proof), span);
        }
        let Some(item) = yielded(iterator) else {
            self.module.error(
                span,
                "rydshift: a value made an iterator of other than the runtime's",
            );
            return None;
        };
        self.made_by_into_iterator(value, &item, iterator, proof, span)
    }

    /// `value`, of `inner`, made an iterator of `item`s as a flattening makes each item of what it
    /// adapts one, which `holder`, the flattening, holds: by the crate's impl of `IntoIterator` or
    /// one a bound hands in, where it is no iterator, and otherwise as its `IntoIterator` makes one.
    pub(super) fn flattened_iterator(
        &self,
        value: SwiftExpression,
        inner: &Type,
        item: &Type,
        holder: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if trait_proof(proofs, StdTrait::Iterator, inner).is_none()
            && let Some(proof) =
                trait_proof(proofs, StdTrait::IntoIterator, inner).filter(|proof| witnessed(proof))
        {
            return self.made_by_into_iterator(value, item, holder, proof, span);
        }
        self.iterator_of(value, inner, proofs, span)
    }

    /// `value` made an iterator of `item`s by the `into_iter` of the impl `proof` selects, which
    /// the standard library's `holder` holds.
    fn made_by_into_iterator(
        &self,
        value: SwiftExpression,
        item: &Type,
        holder: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let made = self
            .module
            .given_type(proof, StdAssociatedType::IntoIter, span)?;
        // The defaults of the impl it is stepped by would pass over items without dropping them.
        if self.module.has_glue(item, span)? {
            return self.module.unsupported(
                Some(span),
                "an iterator with a destructor handed to the standard library",
            );
        }
        // The IR types what holds the iterator by what it was made of, so where only what it
        // makes has glue, nothing would drop it.
        let dropped = self.module.has_glue(&made, span)?;
        if dropped && !self.module.has_glue(holder, span)? {
            return self.module.unsupported(
                Some(span),
                "an iterator with a destructor made of a value without one",
            );
        }
        let witness = self.module.witness_type(proof, span)?;
        let stepping = witness.clone().member(
            &associated_bound_member(StdAssociatedType::IntoIter.as_str(), 0),
            Vec::new(),
        );
        let iterator = SwiftExpression::TypeName(witness)
            .member("intoIter")
            .call(vec![value])
            .tried();
        Some(if dropped {
            SwiftExpression::TypeName(Runtime::SteppedOwning.ty(vec![stepping]))
                .call(vec![iterator, self.module.dropping_closure(&made, span)?])
        } else {
            SwiftExpression::TypeName(Runtime::Stepped.ty(vec![stepping])).call(vec![iterator])
        })
    }
}

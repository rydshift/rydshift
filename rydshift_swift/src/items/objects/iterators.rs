//! A trait object of an iterator trait is the runtime's iterator of its items, which every
//! iterator of the standard library's is already, and which one of the crate's is made, stepped
//! by its impl.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::made::{Pointer, pointer_of};
use super::within::Unsizing;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::iterators::Asked;
use crate::types::iterators::yielded;

impl<'ir> Lowering<'ir, '_> {
    /// `operand`, an iterator whose impl of an iterator trait `proof` selects, as a `dyn Iterator`
    /// behind the same pointer, or what holds one (`within/`). A box's iterator moves into a box of its own,
    /// and drops what it owns as that box drops; a reference to one of the standard library's is
    /// the iterator, which a move of shares.
    pub(crate) fn iterator_object(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // A double-ended iterator's proof stands on the proof that it is an iterator.
        let proofs: Vec<Proof> = std::iter::once(proof)
            .chain(&proof.supertraits)
            .cloned()
            .collect();
        let Some((pointer, concrete)) = pointer_of(&operand.ty, ty) else {
            let value = self.value(operand, out)?;
            let unsizing = Unsizing::Iterator(&proofs);
            return self.unsized_pointer(value, (&operand.ty, ty), &unsizing, span, out);
        };
        match pointer {
            Pointer::Boxed => {
                let value = self.value(operand, out)?;
                let iterator = self.iterator_asked(
                    value.member("value"),
                    concrete,
                    &proofs,
                    Asked::ByObject,
                    span,
                )?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![iterator]))
            }
            Pointer::Shared | Pointer::Mutable => {
                let value = self.value(operand, out)?;
                let iterator = if yielded(concrete).is_some() {
                    value
                } else {
                    self.iterator_asked(value, &operand.ty, &proofs, Asked::ByObject, span)?
                };
                if matches!(pointer, Pointer::Mutable) {
                    self.unwritten_reference(iterator, ty, span, out)
                } else {
                    Some(iterator)
                }
            }
        }
    }
}

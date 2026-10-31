//! A trait object of an iterator trait is the runtime's iterator of its items, which every
//! iterator of the standard library's is already, and which one of the crate's is made, stepped
//! by its impl.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::made::{Pointer, pointer_of};
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::yielded;

impl<'ir> Lowering<'ir, '_> {
    /// `operand`, a box of or a `&mut` of an iterator whose impl of an iterator trait `proof`
    /// selects, as a `dyn Iterator` behind the same pointer. A box's iterator moves into a box of
    /// its own, and drops what it owns as that box drops; a `&mut` of one of the standard
    /// library's is the iterator, which a move of shares.
    pub(crate) fn iterator_object(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((pointer, concrete)) = pointer_of(&operand.ty, ty) else {
            return self.module.unsupported(
                Some(span),
                "a `dyn Iterator` held other than right behind a box or a `&mut`",
            );
        };
        // A double-ended iterator's proof stands on the proof that it is an iterator.
        let proofs: Vec<Proof> = std::iter::once(proof)
            .chain(&proof.supertraits)
            .cloned()
            .collect();
        match pointer {
            Pointer::Boxed => {
                let value = self.value(operand, out)?;
                let iterator = self.iterator_of(value.member("value"), concrete, &proofs, span)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![iterator]))
            }
            Pointer::Mutable => {
                let value = self.value(operand, out)?;
                let iterator = if yielded(concrete).is_some() {
                    value
                } else {
                    self.iterator_of(value, &operand.ty, &proofs, span)?
                };
                self.unwritten_reference(iterator, ty, span, out)
            }
            Pointer::Shared => self.module.unsupported(
                Some(span),
                "a shared borrow of an iterator as a `dyn Iterator`",
            ),
        }
    }
}

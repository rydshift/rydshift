//! A trait object of an iterator trait is the runtime's iterator of its items, which every
//! iterator of the standard library's is already, and which one of the crate's is made, stepped
//! by its impl.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::counted::{Counted, counted_of};
use super::made::{Pointer, pointer_of};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::{changed_in_place, yielded};

impl<'ir> Lowering<'ir, '_> {
    /// `operand`, an iterator whose impl of an iterator trait `proof` selects, as a `dyn Iterator`
    /// behind the same pointer or counted container. A box's iterator moves into a box of its own,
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
        if let Some(counted) = counted_of(&operand.ty, ty) {
            let source = self.value(operand, out)?;
            return self.counted_iterator_object(source, &counted, &proofs, span);
        }
        let Some((pointer, concrete)) = pointer_of(&operand.ty, ty) else {
            return self.module.unsupported(
                Some(span),
                "a `dyn Iterator` held other than right behind a box or a `&mut`",
            );
        };
        match pointer {
            Pointer::Boxed => {
                let value = self.value(operand, out)?;
                let iterator = self.iterator_of(value.member("value"), concrete, &proofs, span)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![iterator]))
            }
            Pointer::Shared | Pointer::Mutable => {
                let value = self.value(operand, out)?;
                let iterator = if yielded(concrete).is_some() {
                    value
                } else {
                    self.iterator_of(value, &operand.ty, &proofs, span)?
                };
                if matches!(pointer, Pointer::Mutable) {
                    self.unwritten_reference(iterator, ty, span, out)
                } else {
                    Some(iterator)
                }
            }
        }
    }

    /// An `Rc` of an iterator, alone or in a `RefCell`, as an `Rc` of its iterator object. The
    /// new view shares the source allocation and, for a cell, its borrow flag.
    fn counted_iterator_object(
        &mut self,
        source: SwiftExpression,
        counted: &Counted<'_>,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (concrete, object) = match counted {
            Counted::Value { concrete, object }
            | Counted::Cell {
                concrete, object, ..
            } => (*concrete, *object),
        };
        let place = self.fresh("place");
        let place_value = SwiftExpression::Name(place.clone());
        let borrowed = Type::Reference {
            mutable: true,
            pointee: Box::new(concrete.clone()),
        };
        let iterator = if changed_in_place(concrete) {
            place_value.member("value")
        } else {
            self.iterator_of(place_value, &borrowed, proofs, span)?
        };
        let making = SwiftExpression::Closure {
            params: vec![(place, Runtime::MutRef.ty(vec![self.ty(concrete, span)?]))],
            throws: None,
            output: self.module.trait_object_type(object, Some(span))?,
            body: vec![Statement::Return(Some(iterator))],
        };
        match counted {
            Counted::Value { .. } => Some(source.member("unsized").call(vec![making])),
            Counted::Cell {
                source: cell,
                target,
                ..
            } => {
                let held_cell = self.fresh("cell");
                let unsized_cell = SwiftExpression::Name(held_cell.clone())
                    .member("value")
                    .member("unsized")
                    .call(vec![making]);
                let cell_making = SwiftExpression::Closure {
                    params: vec![(held_cell, Runtime::MutRef.ty(vec![self.ty(cell, span)?]))],
                    throws: None,
                    output: self.ty(target, span)?,
                    body: vec![Statement::Return(Some(unsized_cell))],
                };
                Some(source.member("unsized").call(vec![cell_making]))
            }
        }
    }
}

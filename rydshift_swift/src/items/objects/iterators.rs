//! A trait object of an iterator trait is the runtime's iterator of its items, which every
//! iterator of the standard library's is already, and which one of the crate's is made, stepped
//! by its impl.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::counted::{Counted, counted_of};
use super::levels::{Holder, holder_of, level_reads};
use super::made::{Pointer, pointer_of};
use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::iterators::Asked;
use crate::types::iterators::yielded;
use crate::types::mutable_reference_is_object;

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
            return self.fielded_iterator_object(operand, &proofs, ty, span, out);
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

    /// `operand`, a pointer to a struct of the crate's whose last field holds an iterator, as the
    /// pointer `ty` of the struct made again around the `dyn Iterator` of it (`levels.rs`). A box
    /// owns the iterator it moves into, which drops what it owns as the box drops; through a
    /// `&mut` or an `Rc` it steps the field where it is.
    fn fielded_iterator_object(
        &mut self,
        operand: &'ir Expression,
        proofs: &[Proof],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((holder, source, target)) = holder_of(&operand.ty, ty) else {
            return self.module.unsupported(
                Some(span),
                "a `dyn Iterator` held other than behind a box, a reference or an `Rc`, or a struct of the crate's behind one",
            );
        };
        let (levels, concrete, _) = self.module.fielded_levels(source, target, span)?;
        let value = self.value(operand, out)?;
        let value = self.spill_typed(value, &operand.ty, span, out)?;
        match holder {
            Holder::Shared => {
                let (reads, leaf) = level_reads(&levels, value);
                let iterator = if yielded(&concrete).is_some() {
                    leaf
                } else {
                    let borrowed = Type::Reference {
                        mutable: false,
                        pointee: Ty::new(concrete.clone()),
                    };
                    self.iterator_asked(leaf, &borrowed, proofs, Asked::ByObject, span)?
                };
                self.rebuilt_levels(&levels, &reads, iterator, span)
            }
            Holder::Boxed => {
                let (reads, leaf) = level_reads(&levels, value.member("value"));
                let iterator =
                    self.iterator_asked(leaf, &concrete, proofs, Asked::ByObject, span)?;
                let made = self.rebuilt_levels(&levels, &reads, iterator, span)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![made]))
            }
            Holder::Mutable => {
                let place = value.member("value");
                let (reads, leaf) = level_reads(&levels, place.clone());
                let iterator = self.lent_iterator(leaf, &concrete, proofs, span)?;
                let made = self.rebuilt_levels(&levels, &reads, iterator, span)?;
                self.written_levels(&levels, made, place, target, span)
            }
            Holder::Counted => {
                let place = self.fresh("place");
                let (reads, leaf) = level_reads(
                    &levels,
                    SwiftExpression::Name(place.clone()).member("value"),
                );
                let iterator = self.lent_iterator(leaf, &concrete, proofs, span)?;
                let made = self.rebuilt_levels(&levels, &reads, iterator, span)?;
                let making = SwiftExpression::Closure {
                    params: vec![(place, Runtime::MutRef.ty(vec![self.ty(source, span)?]))],
                    throws: None,
                    output: self.ty(target, span)?,
                    body: vec![Statement::Return(Some(made))],
                };
                Some(value.member("unsized").call(vec![making]))
            }
        }
    }

    /// The iterator object that steps `leaf`, a place of `concrete`, where it is: the iterator
    /// itself where it is the runtime's, which changes in place, and otherwise its impl's stepping
    /// of the `&mut` of the place.
    fn lent_iterator(
        &mut self,
        leaf: SwiftExpression,
        concrete: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if yielded(concrete).is_some() {
            return Some(leaf);
        }
        let lent = if mutable_reference_is_object(concrete) {
            leaf
        } else {
            let written = self.fresh("written");
            mut_ref(leaf, self.ty(concrete, span)?, written)
        };
        let borrowed = Type::Reference {
            mutable: true,
            pointee: Ty::new(concrete.clone()),
        };
        self.iterator_asked(lent, &borrowed, proofs, Asked::ByObject, span)
    }

    /// An `Rc` of an iterator, alone or in a cell or a lock, or a box of a cell or a lock of one,
    /// as the same pointer of its iterator object. The new view shares the source allocation and,
    /// for a cell or a lock, its borrows or its lock state.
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
            pointee: Ty::new(concrete.clone()),
        };
        let iterator = if mutable_reference_is_object(concrete) {
            place_value.member("value")
        } else {
            self.iterator_asked(place_value, &borrowed, proofs, Asked::ByObject, span)?
        };
        let making = SwiftExpression::Closure {
            params: vec![(place, Runtime::MutRef.ty(vec![self.ty(concrete, span)?]))],
            throws: None,
            output: self.module.trait_object_type(object, Some(span))?,
            body: vec![Statement::Return(Some(iterator))],
        };
        self.counted_view(source, counted, making, span)
    }
}

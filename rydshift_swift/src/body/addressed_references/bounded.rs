//! What generic code is lent by a method of a trait of the standard library's that a bound proves,
//! kept as the place the impl gives: `Deref`, `AsRef`, `Borrow` and `Index` of a type parameter, and
//! a slice indexed by one.

use rydshift_ir::call::{Call, CallItem, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::located::handed_location;
use rydshift_ir::places::{Keeping, indexes, lends_to_change_by_bound};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::references::without_copy;
use super::fixed;
use super::placed::row_element;
use crate::calls::indexing::generic::slice_index_of;
use crate::items::names::lent_name;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::lends_apart;

/// Whether `ty`, behind any reference, is what only a bound says the impls of.
pub(super) fn bounded(ty: &Type) -> bool {
    matches!(
        ty.peel_references(),
        Type::Parameter(_) | Type::Projection { .. }
    )
}

/// Whether `ty`, behind any reference, is a `Cow`, which lends what it borrows where that lies.
fn lends_borrow(ty: &Type) -> bool {
    matches!(ty.peel_references(), Type::Std(StdType::Cow, _))
}

impl<'ir> Lowering<'ir, '_> {
    /// `expression`, a call that gives a reference to `pointee` by an impl a bound proves, as where
    /// what it lends lies: the `MutRef` of that, or the `MutSlice` of a slice. `None` for any other.
    pub(super) fn placed_by_bound(
        &mut self,
        expression: &'ir Expression,
        pointee: &Type,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::Call { call, arguments } = &expression.kind else {
            return None;
        };
        let CallItem::TraitMethod {
            method: TraitMethodId::Std(method),
            ..
        } = &call.item
        else {
            return None;
        };
        let lending = if method.trait_id == StdTrait::Deref {
            "deref"
        } else if method.trait_id == StdTrait::Index {
            "index"
        } else if method.trait_id == StdTrait::View(ViewTrait::AsRef) {
            "asRef"
        } else if method.trait_id == StdTrait::View(ViewTrait::Borrow) {
            "borrow"
        } else {
            return None;
        };
        let made = match arguments.as_slice() {
            [base, index] if indexes(call) && row_element(base.ty.peel_references()).is_some() => {
                if !bounded(&index.ty) {
                    return None;
                }
                self.bounded_index(call, [base, index], expression.span, out)
            }
            [receiver, rest @ ..] if bounded(&receiver.ty) || lends_borrow(&receiver.ty) => self
                .bounded_lending(
                    (call, lending),
                    (receiver, rest),
                    (pointee, expression.span),
                    out,
                ),
            _ => return None,
        };
        Some(made.map(|made| {
            if matches!(pointee, Type::Slice(_)) {
                Runtime::MutSlice.value().call_labelled("slice", made)
            } else {
                made
            }
        }))
    }

    /// Whether `call` lends `given`, a part of what only a bound says the impls of, to change: the
    /// impl's witness places it where the reference to its holder keeps where that lies.
    pub(crate) fn lent_to_change_by_bound(
        &self,
        call: &Call,
        arguments: &[Expression],
        given: &Type,
    ) -> bool {
        let Some(holder) = lends_to_change_by_bound(call, arguments) else {
            return false;
        };
        if let Type::Reference { pointee, .. } = given
            && !self.module.addressed_pointee(holder)
        {
            self.module
                .context
                .addresses
                .borrow_mut()
                .through(holder.clone(), pointee.as_ref().clone());
        }
        true
    }

    /// The element or the range of the row `base` that `index`, of a type parameter, reaches.
    fn bounded_index(
        &mut self,
        call: &'ir Call,
        [base, index]: [&'ir Expression; 2],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let indexing = call
            .proofs
            .first()
            .and_then(|proof| slice_index_of(&proof.nested));
        let (Some(indexing), Some(caller)) = (indexing, handed_location(call)) else {
            self.module.error(
                span,
                "rydshift: an index generic code is handed, without its `SliceIndex`",
            );
            return None;
        };
        let element = row_element(base.ty.peel_references())?.clone();
        let row = self.laid_out_row(base, &element, span, out)?;
        let row = self.spill(row, out);
        let position = self.value(index, out)?;
        let location = self.caller_location(caller, span)?;
        Some(
            self.witness(indexing, span)?
                .member("indexLent")
                .call_with(vec![
                    Argument::unlabelled(position),
                    Argument::unlabelled(row.clone().member("shared")),
                    Argument::unlabelled(row),
                    Argument {
                        label: Some("at".to_owned()),
                        value: location,
                    },
                ])
                .tried(),
        )
    }

    /// The part `receiver`, a reference to a type parameter's value, lends by its impl's `method`: a
    /// `pointee`, which lies where the receiver does once its reference keeps that.
    fn bounded_lending(
        &mut self,
        (call, method): (&'ir Call, &str),
        (receiver, rest): (&'ir Expression, &'ir [Expression]),
        (pointee, span): (&Type, SpanId),
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = call.proofs.first() else {
            self.module.error(
                span,
                "rydshift: a method generic code calls by a bound without the bound's proof",
            );
            return None;
        };
        let place = if self.module.held_reference(&receiver.ty) {
            self.addressed(without_copy(receiver), Keeping::Elsewhere, out)?
        } else {
            if let Type::Reference {
                pointee: holder, ..
            } = &receiver.ty
                && !lends_apart(holder)
            {
                self.module
                    .context
                    .addresses
                    .borrow_mut()
                    .through(holder.as_ref().clone(), pointee.clone());
            }
            fixed(self.value(receiver, out)?)
        };
        let mut handed = vec![Argument::unlabelled(place)];
        for argument in rest {
            handed.push(Argument::unlabelled(self.value(argument, out)?));
        }
        if let Some(caller) = handed_location(call).filter(|_| indexes(call)) {
            handed.push(Argument {
                label: Some("at".to_owned()),
                value: self.caller_location(caller, span)?,
            });
        }
        Some(
            self.witness(proof, span)?
                .member(&lent_name(method))
                .call_with(handed)
                .tried(),
        )
    }
}

//! What generic code is lent by a method of a trait of the standard library's that a bound proves,
//! as the `Ref` of the place the impl gives: `Deref`, `AsRef`, `Borrow` and `Index` of a type
//! parameter (`calls/records/lent.rs`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, CallItem, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{Keeping, lends_to_change_by_bound};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::super::access::without_copy;
use crate::TsCodegen;
use crate::runtime::RuntimeValue;
use crate::runtime::trait_records::LentMember;

/// Whether `ty`, behind any reference, is what only a bound says the impls of.
fn bounded(ty: &Type) -> bool {
    matches!(
        ty.peel_references(),
        Type::Parameter(_) | Type::Projection { .. }
    )
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `call` lends `given`, a part of what only a bound says the impls of, to change: the
    /// impl's record places it where the reference to its holder keeps where that lies.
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
            && !self.addressed_pointee(holder)
        {
            self.addresses
                .borrow_mut()
                .through(holder.clone(), pointee.as_ref().clone());
        }
        true
    }

    /// `expression`, a call that gives a reference to `pointee` by an impl a bound proves, as the
    /// `Ref` of where what it lends lies. `None` for any other.
    pub(super) fn placed_by_bound(
        &self,
        expression: &Expression,
        pointee: &Type,
    ) -> Option<JsExpression<'a>> {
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
        let member = LentMember::of(method.trait_id)?;
        let (receiver, rest) = arguments.split_first()?;
        let cow = matches!(receiver.ty.peel_references(), Type::Std(StdType::Cow, _));
        // So does the `SliceIndex` of an index generic code is handed.
        let indexed = method.trait_id == StdTrait::Index
            && rest.first().is_some_and(|index| bounded(&index.ty));
        if !cow && !indexed && !bounded(&receiver.ty) {
            return None;
        }
        let proof = call.proofs.first()?;
        let record = self.trait_record(proof, expression.span)?;
        let receiver = without_copy(receiver);
        // What the island is answered it reads as its own copy, so no place of what a proxy's method
        // lends is read.
        let forwarded = self.forwarding.get();
        let holder = if forwarded {
            self.compile_expr(receiver)
        } else if self.addressed_reference(&receiver.ty) {
            self.compile_addressed(receiver, Keeping::Elsewhere)
        } else {
            if let Type::Reference {
                pointee: holder, ..
            } = &receiver.ty
                && !indexed
            {
                self.addresses
                    .borrow_mut()
                    .through(holder.as_ref().clone(), pointee.clone());
            }
            self.compile_expr(receiver)
        };
        let mut handed = vec![if rest.is_empty() {
            holder
        } else {
            let name = self.temp("lender");
            self.push(self.js.let_decl(&name, None, Some(holder), true));
            self.js.ident(&name)
        }];
        handed.extend(self.operands(&rest.iter().collect::<Vec<_>>()));
        if method.trait_id == StdTrait::Index {
            handed.extend(self.handed_caller(
                self.record_caller(proof, call.caller, call.site),
                expression.span,
            ));
        }
        let lends = self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "lentBy"),
            [self.js.member(record, member.as_str())],
        );
        Some(self.js.call(lends, handed))
    }
}

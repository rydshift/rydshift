//! The record of an impl that a record it holds refers back to, as the record of a supertrait
//! reaches the blanket impl bounded by its subtrait (`Recurrence::Enclosing`).

use std::collections::HashSet;

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Proof, Recurrence};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::SpanId;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `bound`, made as one that a record it holds refers back to where one does,
    /// or the record being made that `bound` refers back to.
    pub(super) fn knotted_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if bound.recurrence == Recurrence::Enclosing {
            let knots = self.knots.borrow();
            let Some((_, name)) = knots
                .iter()
                .rev()
                .find(|(trait_ref, _)| *trait_ref == bound.trait_ref)
            else {
                self.error(
                    span,
                    "rydshift: a proof refers back to one it is not made inside of; this is a bug in rydshift",
                );
                return None;
            };
            return Some(self.js.ident(name));
        }
        if let Some(record) = self.shared_record(bound) {
            return Some(record);
        }
        // A closed proof refers back to none it is made inside of.
        if self.closed_proof(bound) {
            let record = self.handed_record(bound, span)?;
            return Some(self.share_record(bound, record));
        }
        if !refers_back(bound) {
            return self.handed_record(bound, span);
        }
        self.knotted(&bound.trait_ref, self.record_type(&bound.trait_ref), || {
            self.handed_record(bound, span)
        })
    }

    /// The record of `trait_ref`, of type `ty`, that `make` makes, which what it makes refers
    /// back to as itself.
    pub(crate) fn knotted(
        &self,
        trait_ref: &TraitRef,
        ty: TSType<'a>,
        make: impl FnOnce() -> Option<JsExpression<'a>>,
    ) -> Option<JsExpression<'a>> {
        let name = self.temp("knot");
        self.knots
            .borrow_mut()
            .push((trait_ref.clone(), name.clone()));
        let record = make();
        self.knots.borrow_mut().pop();
        let record = record?;
        // A record that is another's name holds nothing that refers back, and may name one not yet
        // filled, which a knot would read.
        if matches!(record, JsExpression::Identifier(_)) {
            return Some(record);
        }
        let itself = JsParam {
            name,
            ty: Some(ty),
            optional: false,
        };
        Some(self.js.call(
            self.runtime(RuntimeValue::Knot),
            [self.js.arrow_expr(vec![itself], record)],
        ))
    }
}

/// Whether a proof `bound` holds, its supertraits' among them, refers back to `bound` itself.
pub(crate) fn refers_back(bound: &Proof) -> bool {
    recurs(bound, &bound.trait_ref, &mut HashSet::new())
}

/// Whether a proof `proof` holds refers back to the one of `trait_ref` it is made inside of: one
/// it holds of that trait at those types is that proof's own, which those inside it refer to.
/// `met` holds the places of the proofs asked already, as a proof shared by others answers once.
fn recurs(proof: &Proof, trait_ref: &TraitRef, met: &mut HashSet<usize>) -> bool {
    if !met.insert(proof.place()) {
        return false;
    }
    proof
        .nested
        .iter()
        .chain(&proof.supertraits)
        .chain(proof.asserted.as_deref())
        .any(|held| {
            if held.trait_ref == *trait_ref {
                held.recurrence == Recurrence::Enclosing
            } else {
                recurs(held, trait_ref, met)
            }
        })
}

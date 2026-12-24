//! What a call hands generic code that holds values of the callee's type parameters inside another
//! type, behind a `&mut`, in a slice, a cell, an option or a struct of the crate's, where an impl
//! of the crate's for every `Cow` that keeps where what its `Cow` borrows lies pins one of them:
//! each such `Cow` the caller holds handed as a shell of its own placed where its slice lies, so
//! the caller's stays as the caller holds it while the call runs (`handed_reach.rs`), and what a
//! `&mut` lends made the caller's again as the call ends, however it ends.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::given_walk::{Leaf, Reach, Walk};
use super::given_within::{UNWRITTEN, Within};
use crate::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `handed`, at the operand `site` of a call of what declares it `declared`, which
    /// holds values of the callee's type parameters inside another type: each `Cow` an impl for
    /// every `Cow` of `proofs` pins handed as generic code takes it, and what a `&mut` lends made
    /// the caller's again as the call ends.
    pub(in crate::expressions) fn handed_within_cows(
        &self,
        value: JsExpression<'a>,
        (declared, handed): (&Type, &Type),
        proofs: &[Proof],
        site: (SpanId, usize),
    ) -> JsExpression<'a> {
        // A value of the parameter itself, or a shared reference to one, is `witnessed_cow`'s.
        let own = match declared {
            Type::Reference {
                mutable: false,
                pointee,
            } => pointee.as_ref(),
            other => other,
        };
        if matches!(own, Type::Parameter(_)) {
            return value;
        }
        self.handed_walked(value, (declared, handed), (proofs, UNWRITTEN), site)
    }

    /// `value`, of `handed`, at the operand `site`, walked as what is handed to what declares it
    /// `declared`, and refused as `unwritten` says where it holds what no conversion is written of.
    pub(super) fn handed_walked(
        &self,
        value: JsExpression<'a>,
        (declared, handed): (&Type, &Type),
        (proofs, unwritten): (&[Proof], &str),
        site: (SpanId, usize),
    ) -> JsExpression<'a> {
        let (span, _) = site;
        // A value of a type that is `Copy` holds only what the caller shares, which it goes on
        // holding as the call runs.
        let reach = if self.is_copy(handed) {
            Reach::Shared
        } else {
            Reach::Exclusive
        };
        let probe = Walk {
            site: Some(site),
            ..Walk::at(Leaf::Handed(reach))
        };
        match self.within((declared, handed), proofs, probe) {
            Within::Nothing => value,
            Within::Unwritten => {
                self.error(span, unwritten);
                value
            }
            Within::Remade => {
                let lending = self.spill_inferred("lending", self.given_by("lending", Vec::new()));
                let walk = Walk {
                    lending: &lending,
                    ..probe
                };
                let placed = self.remade_within(value, (declared, handed), proofs, walk);
                let returned = self.given_by("returned", vec![self.js.ident(&lending)]);
                self.lent_restores
                    .borrow_mut()
                    .push(self.js.expr_stmt(returned));
                placed
            }
        }
    }
}

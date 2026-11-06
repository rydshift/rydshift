//! A call of a method of `fmt::Write` on a writer the runtime does not model: through the record
//! of its impl, which a crate's impl or a bound hands, the blanket impl for `&mut W` being `W`'s
//! with the writer it borrows.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::Written;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::ordering::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `written` of the writer `arguments` borrows first, of the impl `proof` selects.
    pub(super) fn write_call(
        &self,
        written: Written,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values = self.operands(arguments).into_iter();
        let (Some(writer), Some(value)) = (values.next(), values.next()) else {
            return self.rejected(span, "rydshift: a write without its writer and value");
        };
        self.written_through(written, proof, writer, value, span)
    }

    /// `written` of `writer`, a `&mut` of the type `proof` proves `fmt::Write` of.
    fn written_through(
        &self,
        written: Written,
        proof: &Proof,
        writer: JsExpression<'a>,
        value: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if let (ProofSource::Standard, Type::Reference { mutable: true, .. }) =
            (&proof.source, &proof.trait_ref.self_ty)
        {
            let Some(borrowed) = proof
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::FmtWrite))
            else {
                return self.rejected(
                    span,
                    "rydshift: a write through a borrow without its writer's",
                );
            };
            // What the writer borrows, read out of the borrow of it where that is a reference object.
            let inner = if self.reference_is_boxed(&proof.trait_ref.self_ty) {
                self.js.member(writer, ReferenceField::Value.as_str())
            } else {
                writer
            };
            return self.written_through(written, borrowed, inner, value, span);
        }
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        self.js.call(
            self.js
                .member(record, TraitMethod::of_written(written).as_str()),
            [writer, value],
        )
    }
}

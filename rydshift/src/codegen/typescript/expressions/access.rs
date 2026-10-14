//! Index and field reads, and the place they read.

use oxc_ast::ast::Expression as JsExpression;

use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::RangeField;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::vec::VecMethod;
use super::super::{TsCodegen, index_number};
use crate::codegen::traits::Codegen;
use crate::ir::call::{Proof, ProofSource};
use crate::ir::expression::{Expression, ExpressionKind, StdField};
use crate::ir::symbol::SymbolId;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn index_read(
        &self,
        base: &Expression,
        index: &Expression,
        proof: &Proof,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let base = without_copy(base);
        if matches!(
            proof.source,
            ProofSource::Local(_)
                | ProofSource::EnclosingBound { .. }
                | ProofSource::AssociatedTypeBound { .. }
        ) && let Some(record) = self.trait_record(proof, expression.span)
        {
            return self.js.call(
                self.js.member(record, TraitMethod::Index.as_str()),
                self.operands(&[base, index]),
            );
        }
        let values = self.operands(&[base, index]);
        self.js.call(
            self.runtime_member(RuntimeValue::Vec, VecMethod::Index.as_str()),
            values,
        )
    }

    pub(super) fn tuple_field(&self, base: &Expression, index: &usize) -> JsExpression<'a> {
        let js = &self.js;
        let base = self.compile_expr(without_copy(base));
        js.index(base, js.number(index_number(*index)))
    }

    pub(super) fn field_read(
        &self,
        base: &Expression,
        symbol: &SymbolId,
        variant: &usize,
        field: &usize,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let base = self.compile_expr(without_copy(base));
        match self.naming.fields.get(&(*symbol, *variant, *field)) {
            Some(key) => js.member(base, key),
            None => self.rejected(expression.span, "rydshift: unresolved field name"),
        }
    }

    pub(super) fn std_field_read(&self, base: &Expression, field: &StdField) -> JsExpression<'a> {
        let js = &self.js;
        let field = match field {
            StdField::RangeStart => RangeField::Start,
            StdField::RangeEnd => RangeField::End,
        };
        js.member(self.compile_expr(without_copy(base)), field.as_str())
    }
}

/// The place a projection or borrow reads. A `Copy` there duplicates that place
/// before the field, index or reference is taken.
pub(super) fn without_copy(expression: &Expression) -> &Expression {
    match &expression.kind {
        ExpressionKind::Copy { operand, .. } => without_copy(operand),
        ExpressionKind::Literal(_)
        | ExpressionKind::Local(_)
        | ExpressionKind::Item(_)
        | ExpressionKind::Static(_)
        | ExpressionKind::StaticMut(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::StdFunction(_)
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Unary { .. }
        | ExpressionKind::Cast(_)
        | ExpressionKind::Coerce { .. }
        | ExpressionKind::Binary { .. }
        | ExpressionKind::Logical { .. }
        | ExpressionKind::Let { .. }
        | ExpressionKind::Call { .. }
        | ExpressionKind::CallValue { .. }
        | ExpressionKind::Closure { .. }
        | ExpressionKind::Yield(_)
        | ExpressionKind::Scope { .. }
        | ExpressionKind::Temporary { .. }
        | ExpressionKind::Try { .. }
        | ExpressionKind::If { .. }
        | ExpressionKind::Match { .. }
        | ExpressionKind::For { .. }
        | ExpressionKind::Loop { .. }
        | ExpressionKind::Labelled { .. }
        | ExpressionKind::Break { .. }
        | ExpressionKind::Continue { .. }
        | ExpressionKind::Block(_)
        | ExpressionKind::Assign { .. }
        | ExpressionKind::AssignOp { .. }
        | ExpressionKind::Return(_)
        | ExpressionKind::Borrow { .. }
        | ExpressionKind::Deref(_)
        | ExpressionKind::Tuple(_)
        | ExpressionKind::Array(_)
        | ExpressionKind::Repeat { .. }
        | ExpressionKind::Adt { .. }
        | ExpressionKind::StdAdt { .. }
        | ExpressionKind::Range { .. }
        | ExpressionKind::Index { .. }
        | ExpressionKind::TupleField { .. }
        | ExpressionKind::Field { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::FormatArguments { .. } => expression,
    }
}

//! Index and field reads, and the place they read.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::{Expression, ExpressionKind, StdField};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SymbolId};
use rydshift_ir::types::{IntType, Type};

use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynMade;
use super::super::runtime::javascript::std_field_member;
use super::super::runtime::trait_records::TraitMethod;
use super::super::runtime::vec::VecMethod;
use super::super::{TsCodegen, index_number};
use super::program_callables::references::FieldPlace;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn index_read(
        &self,
        base: &Expression,
        index: &Expression,
        proof: &Proof,
        caller: Option<CallerLocation>,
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
        let mut values = self.operands(&[base, index]);
        if let Some(position) = values.pop() {
            values.push(self.runtime_index(position, &index.ty));
        }
        if self.unchecked()
            && matches!(index.ty.peel_references(), Type::Int(IntType::Usize))
            && matches!(
                base.ty.peel_references(),
                Type::Array { .. } | Type::Std(StdType::Vec, _)
            )
            && values.len() == 2
            && let (Some(position), Some(array)) = (values.pop(), values.pop())
        {
            return self.js.as_type(
                self.js.index(array, position),
                self.compile_type(&expression.ty),
            );
        }
        // An index out of bounds panics where the index is.
        let method = if self.unchecked() {
            VecMethod::IndexUnchecked
        } else {
            values.extend(self.handed_caller(caller, expression.span));
            VecMethod::Index
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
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
        let base = self.compile_expr(without_copy(base));
        match self.naming.fields.get(&(*symbol, *variant, *field)) {
            Some(key) => self.field_given(
                self.js.member(base, key),
                FieldPlace {
                    symbol: *symbol,
                    variant: *variant,
                    field: *field,
                },
                &expression.ty,
                expression.span,
            ),
            None => self.rejected(expression.span, "rydshift: unresolved field name"),
        }
    }

    /// What a method that takes the value of `object`, a trait object, by `&mut` is handed: a
    /// place of its data where its vtable says a `&mut` of the value is one, the data otherwise.
    pub(crate) fn object_place(&self, object: JsExpression<'a>) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Dyn, DynMade::Place.as_str()),
            [object],
        )
    }

    pub(super) fn std_field_read(&self, base: &Expression, field: &StdField) -> JsExpression<'a> {
        let value = self.compile_expr(without_copy(base));
        match std_field_member(*field) {
            Some(member) => self.js.member(value, member),
            None => value,
        }
    }
}

/// The place a projection or borrow reads. A `Copy` there duplicates that place
/// before the field, index or reference is taken.
pub(crate) fn without_copy(expression: &Expression) -> &Expression {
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
        | ExpressionKind::Computed { .. }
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
        | ExpressionKind::FormatArguments { .. }
        | ExpressionKind::IntegerCrossing { .. } => expression,
    }
}

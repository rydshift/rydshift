//! Index and field reads, and the place they read.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::{Expression, ExpressionKind, StdField};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SymbolId};
use rydshift_ir::types::{IntType, Type};

use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::{DynField, DynMade};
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
        let base_ty = &without_copy(base).ty;
        let base = self.compile_expr(without_copy(base));
        match self.naming.fields.get(&(*symbol, *variant, *field)) {
            Some(key) => self.field_given(
                self.struct_field(base, base_ty, key, &expression.ty),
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

    /// The field `key`, of type `field_ty`, of `base`, a value of `base_ty`. A struct that holds a
    /// trait object in its last field is the data of a pair with the vtable: its fields are read
    /// out of that, and the last one is a pair of its own, with the vtable.
    pub(crate) fn struct_field(
        &self,
        base: JsExpression<'a>,
        base_ty: &Type,
        key: &str,
        field_ty: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let base_ty = base_ty.peel_references();
        let Some(unsized_field) = self.unsized_field(base_ty) else {
            return js.member(base, key);
        };
        if *field_ty != unsized_field {
            return js.member(js.member(base, DynField::Data.as_str()), key);
        }
        // The field's object reads and writes its data in the struct, so a method that takes it
        // by `&mut` writes the struct's field.
        let pair = self.spill("held", base, base_ty);
        let key = key.parse::<u32>().map_or_else(
            |_| js.string(key),
            |position| js.number(f64::from(position)),
        );
        js.call(
            self.runtime_member(RuntimeValue::Dyn, DynMade::Field.as_str()),
            [
                js.member(js.ident(&pair), DynField::Data.as_str()),
                key,
                js.ident(&pair),
            ],
        )
    }

    /// What a method that takes the value of `object`, a trait object, by `&mut` is handed: a
    /// place of its data where its vtable says a `&mut` of the value is one, the data otherwise.
    pub(crate) fn object_place(&self, object: JsExpression<'a>) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Dyn, DynMade::Place.as_str()),
            [object],
        )
    }

    /// `holder`, what `field_holder` gives for a value of `base_ty`, held in a binding of the
    /// type it is: the struct itself, its trait object erased where it is a pair's data.
    pub(crate) fn spill_holder(&self, holder: JsExpression<'a>, base_ty: &Type) -> String {
        let data = self.unsized_field(base_ty.peel_references()).is_some();
        let erased = self.erase_dyn.replace(data || self.erase_dyn.get());
        let name = self.spill("place", holder, base_ty);
        self.erase_dyn.set(erased);
        name
    }

    /// The object whose field `field` is: `base` itself, or the data of its pair where it holds
    /// a trait object. `None` where the field is that trait object, which is no place of its own.
    pub(crate) fn field_holder(
        &self,
        base: JsExpression<'a>,
        base_ty: &Type,
        field_ty: &Type,
    ) -> Option<JsExpression<'a>> {
        match self.unsized_field(base_ty.peel_references()) {
            None => Some(base),
            Some(unsized_field) if *field_ty == unsized_field => None,
            Some(_) => Some(self.js.member(base, DynField::Data.as_str())),
        }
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

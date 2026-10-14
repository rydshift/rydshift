//! Stores, compound assignment, mutable borrows, and `?`.

use oxc_ast::ast::{AssignmentTarget, Expression as JsExpression};

use super::super::super::js::Param as JsParam;
use super::super::super::runtime::javascript::{ReferenceField, ResultField};
use super::super::super::runtime::ordering::TraitMethod;
use super::super::super::runtime::{MemMethod, RuntimeValue};
use super::super::super::types::boxed_mutable_reference;
use super::super::super::{TsCodegen, index_number};
use super::super::properties::is_total;
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::index::CrateIndex;
use crate::ir::call::Proof;
use crate::ir::expression::{Expression, ExpressionKind, PlaceStep};
use crate::ir::operator::BinaryOp;
use crate::ir::std_item::StdType;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn mutable_borrow(
        &self,
        place: &Expression,
        span: SpanId,
    ) -> oxc_ast::ast::Expression<'a> {
        if let ExpressionKind::Copy { operand: inner, .. } = &place.kind {
            return self.mutable_borrow(inner, span);
        }
        if let ExpressionKind::Borrow {
            mutable: true,
            place: inner,
        } = &place.kind
        {
            return self.mutable_borrow(inner, span);
        }
        if !self.reference_is_boxed(&place.ty) {
            return self.compile_expr(place);
        }
        if let ExpressionKind::Deref(inner) = &place.kind
            && matches!(
                &inner.ty,
                Type::Reference { mutable: true, pointee }
                    if self.reference_is_boxed(pointee)
            )
        {
            return self.compile_expr(inner);
        }
        if let ExpressionKind::Index {
            base,
            index,
            proof: _,
            mutable,
        } = &place.kind
        {
            return self.mutable_index_reference(mutable.as_deref(), base, index, place.span);
        }
        if let ExpressionKind::Field {
            base,
            symbol,
            variant,
            field,
        } = &place.kind
            && let Some(key) = self.naming.fields.get(&(*symbol, *variant, *field))
        {
            let base_name = self.spill("place", self.compile_place(base), &base.ty);
            let replacement = self.temp("value");
            let getter = self
                .js
                .arrow_expr(Vec::new(), self.js.member(self.js.ident(&base_name), key));
            let setter = self.js.arrow(
                vec![JsParam {
                    name: replacement.clone(),
                    ty: Some(self.compile_type(&place.ty)),
                    optional: false,
                }],
                None,
                vec![self.js.expr_stmt(self.js.assign(
                    self.js.target_member(self.js.ident(&base_name), key),
                    self.js.ident(&replacement),
                ))],
            );
            return self
                .js
                .call(self.runtime(RuntimeValue::Ref), [getter, setter]);
        }
        if let ExpressionKind::TupleField { base, index } = &place.kind {
            let base_name = self.spill("place", self.compile_place(base), &base.ty);
            let replacement = self.temp("value");
            let getter_index = self.js.number(index_number(*index));
            let getter = self.js.arrow_expr(
                Vec::new(),
                self.js.index(self.js.ident(&base_name), getter_index),
            );
            let setter = self.js.arrow(
                vec![JsParam {
                    name: replacement.clone(),
                    ty: Some(self.compile_type(&place.ty)),
                    optional: false,
                }],
                None,
                vec![self.js.expr_stmt(self.js.assign(
                    self.js.target_index(
                        self.js.ident(&base_name),
                        self.js.number(index_number(*index)),
                    ),
                    self.js.ident(&replacement),
                ))],
            );
            return self
                .js
                .call(self.runtime(RuntimeValue::Ref), [getter, setter]);
        }
        let name = if let ExpressionKind::Local(local) = place.kind {
            let Some(name) = self.local_name(local) else {
                return self.rejected(span, "rydshift: mutable borrow of an unbound local");
            };
            name
        } else {
            let name = self.temp("borrow");
            let value = self.compile_expr(place);
            self.push(self.js.let_decl(
                &name,
                Some(self.compile_type(&place.ty)),
                Some(value),
                false,
            ));
            name
        };
        let replacement = self.temp("value");
        let getter = self.js.arrow_expr(Vec::new(), self.js.ident(&name));
        let setter = self.js.arrow(
            vec![JsParam {
                name: replacement.clone(),
                ty: Some(self.compile_type(&place.ty)),
                optional: false,
            }],
            None,
            vec![
                self.js.expr_stmt(
                    self.js
                        .assign(self.js.target_ident(&name), self.js.ident(&replacement)),
                ),
            ],
        );
        self.js
            .call(self.runtime(RuntimeValue::Ref), [getter, setter])
    }

    pub(crate) fn try_expression(
        &self,
        operand: &Expression,
        error_conversion: Option<&Proof>,
        span: SpanId,
    ) -> oxc_ast::ast::Expression<'a> {
        let value = self.compile_expr(operand);
        let name = self.spill("try", value, &operand.ty);
        match operand.ty.peel_references() {
            Type::Std(StdType::Option, _) => {
                let failed = self.js.binary(
                    self.js.ident(&name),
                    oxc_ast::ast::BinaryOperator::StrictEquality,
                    self.js.null(),
                );
                self.push(
                    self.js
                        .if_stmt(failed, vec![self.js.ret(Some(self.js.null()))], None),
                );
                self.js.call(
                    self.runtime(RuntimeValue::UnwrapSome),
                    [self.js.ident(&name)],
                )
            }
            Type::Std(StdType::Result, _) => {
                let failed = self.js.not(
                    self.js
                        .member(self.js.ident(&name), ResultField::Ok.as_str()),
                );
                let error = self
                    .js
                    .member(self.js.ident(&name), ResultField::Error.as_str());
                let error = match error_conversion {
                    Some(conversion) => match self.trait_record(conversion, span) {
                        Some(record) => self
                            .js
                            .call(self.js.member(record, TraitMethod::From.as_str()), [error]),
                        None => self.rejected(span, "rydshift: `?` conversion without its proof"),
                    },
                    None => error,
                };
                let residual = self.js.call(self.runtime(RuntimeValue::Err), [error]);
                self.push(
                    self.js
                        .if_stmt(failed, vec![self.js.ret(Some(residual))], None),
                );
                self.js
                    .member(self.js.ident(&name), ResultField::Value.as_str())
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => self.rejected(span, "rydshift: `?` on this type is not generated"),
        }
    }

    /// `value`, the value of an assignment to `target`, evaluated now when the place is computed
    /// by code that can be seen to run: Rust evaluates the value assigned before the place it
    /// goes to, and so does a compound assignment of a primitive.
    fn evaluated_first(
        &self,
        value: JsExpression<'a>,
        target: &Expression,
        ty: &Type,
    ) -> JsExpression<'a> {
        if is_total(&value) || matches!(target.place_step(), Some(PlaceStep::Local(_))) {
            value
        } else {
            self.js.ident(&self.spill("value", value, ty))
        }
    }

    pub(crate) fn assign(&self, target: &Expression, value: &Expression, span: SpanId) {
        let js = &self.js;
        let compiled = self.compile_expr(value);
        let target = if let ExpressionKind::Copy { operand: inner, .. } = &target.kind {
            inner.as_ref()
        } else {
            target
        };
        let value = self.evaluated_first(compiled, target, &value.ty);
        if self.needs_drop(&target.ty) {
            self.assign_dropping(target, value, span);
            return;
        }
        if let ExpressionKind::Deref(reference) = &target.kind
            && self.generic_reference(&reference.ty)
        {
            let store = js.call(
                self.runtime(RuntimeValue::AssignThrough),
                [self.compile_expr(reference), value],
            );
            self.push(js.expr_stmt(store));
            return;
        }
        if let Some(replaced) = replaced_in_place(target, self.index) {
            let call = js.call(
                self.runtime_member(RuntimeValue::Mem, replaced.method.as_str()),
                [self.compile_expr(replaced.reference), value],
            );
            self.push(js.expr_stmt(call));
            return;
        }
        if let Some(target) = self.assignment_target(target, span) {
            self.push(js.expr_stmt(js.assign(target, value)));
        }
    }

    /// Stores `value` in a place whose old value has drop glue. Rust computes the new value
    /// first, drops the old one, and stores the new one even when that drop panics.
    fn assign_dropping(
        &self,
        target: &Expression,
        value: oxc_ast::ast::Expression<'a>,
        span: SpanId,
    ) {
        let js = &self.js;
        if let Some(PlaceStep::Local(local)) = target.place_step() {
            self.assign_dropping_local(local, value, span);
            return;
        }
        let unsupported =
            "rydshift: an assignment that drops the old value of this place is not generated yet";
        if let Some(replaced) = replaced_in_place(target, self.index) {
            // The reference is evaluated once and named: both the drop and the store use it.
            let reference = self.held_base(
                self.compile_expr(replaced.reference),
                &replaced.reference.ty,
            );
            let value = if is_total(&value) {
                value
            } else {
                js.ident(&self.spill("new", value, &target.ty))
            };
            let Some(drop) = self.drop_statement(&target.ty, js.ident(&reference), span) else {
                return;
            };
            let replace = js.call(
                self.runtime_member(RuntimeValue::Mem, replaced.method.as_str()),
                [js.ident(&reference), value],
            );
            self.push(js.try_finally(vec![drop], vec![js.expr_stmt(replace)]));
            return;
        }
        // What a reference to a type parameter held is taken out as it is replaced: a caller
        // that keeps the value as an object goes on naming the same object.
        if let ExpressionKind::Deref(reference) = &target.kind
            && self.generic_reference(&reference.ty)
        {
            let replaced = js.call(
                self.runtime_member(RuntimeValue::Mem, MemMethod::ReplaceThrough.as_str()),
                [self.compile_expr(reference), value],
            );
            let old = self.spill("old", replaced, &target.ty);
            if let Some(drop) = self.drop_statement(&target.ty, js.ident(&old), span) {
                self.push(drop);
            }
            return;
        }
        let place = match target.place_step() {
            Some(PlaceStep::Field(_) | PlaceStep::Deref(_)) => self.read_and_write(target, span),
            Some(
                PlaceStep::Local(_)
                | PlaceStep::StdField(_)
                | PlaceStep::Index { .. }
                | PlaceStep::Copy(_),
            )
            | None => None,
        };
        let Some((stored, place)) = place else {
            self.error(span, unsupported);
            return;
        };
        let old = self.spill("old", stored, &target.ty);
        self.push(js.expr_stmt(js.assign(place, value)));
        // A part of a local that moved out has nothing left to drop, and is whole again.
        if let Some((local, path)) = target.part_of_local() {
            for statement in self.replaced_part_drops(local, &path, &target.ty, &old) {
                self.push(statement);
            }
            return;
        }
        if let Some(drop) = self.drop_statement(&target.ty, js.ident(&old), span) {
            self.push(drop);
        }
    }

    pub(crate) fn assign_op(
        &self,
        op: BinaryOp,
        target: &Expression,
        value: &Expression,
        span: SpanId,
    ) {
        let js = &self.js;
        let compiled = self.compile_expr(value);
        let target = if let ExpressionKind::Copy { operand: inner, .. } = &target.kind {
            inner.as_ref()
        } else {
            target
        };
        let value = self.evaluated_first(compiled, target, &value.ty);
        if let ExpressionKind::Index {
            base,
            index,
            proof: _,
            mutable,
        } = &target.kind
        {
            let reference =
                self.mutable_index_reference(mutable.as_deref(), base, index, target.span);
            let name = self.temp("index");
            self.push(js.let_decl(&name, None, Some(reference), true));
            let current = js.member(js.ident(&name), ReferenceField::Value.as_str());
            let result = self.binary(op, current, value, &target.ty, None, span);
            let place = js.target_member(js.ident(&name), ReferenceField::Value.as_str());
            self.push(js.expr_stmt(js.assign(place, result)));
            return;
        }
        if let Some((read, place)) = self.read_and_write(target, span) {
            let result = self.binary(op, read, value, &target.ty, None, span);
            self.push(js.expr_stmt(js.assign(place, result)));
        }
    }

    /// A place as an expression to read and a target to write, with what the place is computed
    /// from evaluated once.
    fn read_and_write(
        &self,
        target: &Expression,
        span: SpanId,
    ) -> Option<(JsExpression<'a>, AssignmentTarget<'a>)> {
        let js = &self.js;
        if let ExpressionKind::Deref(reference) = &target.kind
            && matches!(
                &reference.ty,
                Type::Reference { mutable: true, pointee } if self.reference_is_boxed(pointee)
            )
        {
            let held = self.held_base(self.compile_expr(reference), &reference.ty);
            let field = ReferenceField::Value.as_str();
            return Some((
                js.member(js.ident(&held), field),
                js.target_member(js.ident(&held), field),
            ));
        }
        if let ExpressionKind::Field {
            base,
            symbol,
            variant,
            field,
        } = &target.kind
        {
            let key = self.naming.fields.get(&(*symbol, *variant, *field))?;
            let held = self.held_base(self.compile_place(base), &base.ty);
            return Some((
                js.member(js.ident(&held), key),
                js.target_member(js.ident(&held), key),
            ));
        }
        if let ExpressionKind::TupleField { base, index } = &target.kind {
            let held = self.held_base(self.compile_place(base), &base.ty);
            return Some((
                js.index(js.ident(&held), js.number(index_number(*index))),
                js.target_index(js.ident(&held), js.number(index_number(*index))),
            ));
        }
        let read = self.compile_expr(target);
        Some((read, self.assignment_target(target, span)?))
    }

    /// The name `base` is held under: its own when it is a variable, a temporary otherwise.
    fn held_base(&self, base: JsExpression<'a>, ty: &Type) -> String {
        match &base {
            JsExpression::Identifier(identifier) => identifier.name.to_string(),
            _ => self.spill("place", base, ty),
        }
    }
}

/// An assignment through a mutable reference that overwrites the value it points at.
struct ReplacedInPlace<'ir> {
    reference: &'ir Expression,
    method: MemMethod,
}

fn replaced_in_place<'target>(
    target: &'target Expression,
    index: &CrateIndex<'_>,
) -> Option<ReplacedInPlace<'target>> {
    let ExpressionKind::Deref(reference) = &target.kind else {
        return None;
    };
    let Type::Reference {
        mutable: true,
        pointee,
    } = &reference.ty
    else {
        return None;
    };
    if boxed_mutable_reference(pointee, index) {
        return None;
    }
    let method = if matches!(
        pointee.peel_references(),
        Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _)
    ) {
        MemMethod::ReplaceArray
    } else {
        MemMethod::ReplaceObject
    };
    Some(ReplacedInPlace { reference, method })
}

//! Stores, compound assignment and mutable borrows.

mod dropping;

use oxc_ast::ast::{AssignmentTarget, Expression as JsExpression};
use rydshift_ir::adt::AdtKind;
use rydshift_ir::call::ProofSource;
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{IntType, Type};

use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::javascript::{ReferenceField, std_field_member};
use super::super::super::runtime::vec::VecMethod;
use super::super::super::{TsCodegen, index_number};
use super::super::program_callables::references::FieldPlace;
use super::super::properties::{is_constant, is_total};
use crate::expressions::construction::binary::OperatorDispatch;
use dropping::replaced_in_place;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn mutable_borrow(
        &self,
        place: &Expression,
        span: SpanId,
    ) -> oxc_ast::ast::Expression<'a> {
        self.mutable_borrow_with_holding(place, span, false)
    }

    pub(crate) fn boxed_mutable_borrow(
        &self,
        place: &Expression,
        span: SpanId,
    ) -> oxc_ast::ast::Expression<'a> {
        self.mutable_borrow_with_holding(place, span, true)
    }

    fn mutable_borrow_with_holding(
        &self,
        place: &Expression,
        span: SpanId,
        boxed: bool,
    ) -> oxc_ast::ast::Expression<'a> {
        if let ExpressionKind::Copy { operand: inner, .. } = &place.kind {
            return self.mutable_borrow_with_holding(inner, span, boxed);
        }
        if let ExpressionKind::Borrow {
            mutable: true,
            place: inner,
        } = &place.kind
        {
            let borrow = self.mutable_borrow_with_holding(inner, span, boxed);
            // A borrow of a borrow is the place that holds the inner one.
            return if boxed || !self.reference_is_boxed(&place.ty) {
                borrow
            } else {
                self.js.call(self.runtime(RuntimeValue::CellRef), [borrow])
            };
        }
        if let ExpressionKind::StdField { base, field } = &place.kind
            && std_field_member(*field).is_none()
        {
            return self.mutable_borrow_with_holding(base, span, boxed);
        }
        // A box is the value it holds, so what it holds is borrowed where the box is.
        // A trait object is that object, which nothing replaces.
        if let ExpressionKind::Deref(holder) = &place.kind
            && matches!(holder.ty, Type::Std(StdType::Box, _))
            && !matches!(place.ty, Type::TraitObject(_))
        {
            return self.mutable_borrow_with_holding(holder, span, true);
        }
        if !boxed && !self.reference_is_boxed(&place.ty) {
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
            caller,
        } = &place.kind
        {
            return self.mutable_index_reference(
                mutable.as_deref(),
                base,
                index,
                *caller,
                place.span,
            );
        }
        if let ExpressionKind::Field {
            base,
            symbol,
            variant,
            field,
        } = &place.kind
            && let Some(key) = self.naming.fields.get(&(*symbol, *variant, *field))
        {
            // A mutable borrow of the trait object a struct holds is the pair it is read as.
            let Some(holder) = self.field_holder(self.compile_place(base), &base.ty, &place.ty)
            else {
                return self.struct_field(self.compile_place(base), &base.ty, key, &place.ty);
            };
            let is_struct = self
                .index
                .adt(*symbol)
                .and_then(|adt| adt.fields())
                .is_some_and(|fields| fields.kind == AdtKind::Struct);
            let field_place = FieldPlace {
                symbol: *symbol,
                variant: *variant,
                field: *field,
            };
            if is_struct {
                let key_expr = key.parse::<u32>().map_or_else(
                    |_| self.js.string(key),
                    |position| self.js.number(f64::from(position)),
                );
                let reference = self
                    .js
                    .call(self.runtime(RuntimeValue::FieldRef), [holder, key_expr]);
                return self.field_borrow_given(reference, field_place, &place.ty, span);
            }
            let base_name = self.spill_holder(holder, &base.ty);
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
            let reference = self
                .js
                .call(self.runtime(RuntimeValue::Ref), [getter, setter]);
            return self.field_borrow_given(reference, field_place, &place.ty, span);
        }
        if let ExpressionKind::TupleField { base, index } = &place.kind {
            return self.js.call(
                self.runtime(RuntimeValue::FieldRef),
                [
                    self.compile_place(base),
                    self.js.number(index_number(*index)),
                ],
            );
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
        let value_ty = value.ty.clone();
        let compiled = self.compile_expr(value);
        let target = if let ExpressionKind::Copy { operand: inner, .. } = &target.kind {
            inner.as_ref()
        } else {
            target
        };
        let value = self.evaluated_first(compiled, target, &value_ty);
        if self.needs_drop(&target.ty) {
            self.assign_dropping(target, value, span);
            return;
        }
        if let Some(storage) = self.kept_storage(target) {
            if let Some((held, place)) = self.read_and_write(target, span) {
                let stored = self.overwritten(held, value, &storage, span);
                self.push(js.expr_stmt(js.assign(place, stored)));
            }
            return;
        }
        if let Some(reference) = self.written_reference(target) {
            let store = js.call(
                self.runtime(RuntimeValue::AssignThrough),
                [self.compile_expr(reference), value],
            );
            self.push(js.expr_stmt(store));
            return;
        }
        if let Some(replaced) = replaced_in_place(target, self.index) {
            let value = match self.try_assign_struct_fields(replaced.reference, &target.ty, value) {
                Ok(()) => return,
                Err(value) => value,
            };
            let call = js.call(
                self.runtime_member(RuntimeValue::Mem, replaced.method.as_str()),
                [self.compile_expr(replaced.reference), value],
            );
            self.push(js.expr_stmt(call));
            return;
        }
        if let ExpressionKind::Index {
            base,
            index,
            proof: _,
            mutable,
            caller,
        } = &target.kind
            && !mutable.as_deref().is_some_and(|proof| {
                matches!(
                    proof.source,
                    ProofSource::Local(_)
                        | ProofSource::EnclosingBound { .. }
                        | ProofSource::AssociatedTypeBound { .. }
                )
            })
            && matches!(index.ty.peel_references(), Type::Int(IntType::Usize))
            && matches!(
                base.ty.peel_references(),
                Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _)
            )
        {
            let array = self.compile_place(base);
            let position = self.runtime_index(self.compile_expr(index), &index.ty);
            if self.unchecked() {
                if matches!(
                    base.ty.peel_references(),
                    Type::Array { .. } | Type::Std(StdType::Vec, _)
                ) {
                    self.push(js.expr_stmt(js.assign(js.target_index(array, position), value)));
                } else {
                    self.push(js.expr_stmt(js.call(
                        self.runtime_member(RuntimeValue::Vec, VecMethod::Set.as_str()),
                        [array, position, value],
                    )));
                }
            } else {
                self.push(
                    js.expr_stmt(
                        js.call(
                            self.runtime_member(RuntimeValue::Vec, VecMethod::SetIndex.as_str()),
                            [array, position, value]
                                .into_iter()
                                .chain(self.handed_caller(*caller, span)),
                        ),
                    ),
                );
            }
            return;
        }
        if let Some(target) = self.assignment_target(target, span) {
            self.push(js.expr_stmt(js.assign(target, value)));
        }
    }

    pub(crate) fn assign_op(
        &self,
        op: BinaryOp,
        target: &Expression,
        value: &Expression,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) {
        let js = &self.js;
        let value_ty = value.ty.clone();
        let compiled = self.compile_expr(value);
        let target = if let ExpressionKind::Copy { operand: inner, .. } = &target.kind {
            inner.as_ref()
        } else {
            target
        };
        let value = self.evaluated_first(compiled, target, &value_ty);
        if let Some((read, place)) = self.read_and_write(target, span) {
            let result = self.binary(
                op,
                read,
                value,
                &target.ty,
                OperatorDispatch {
                    proof: None,
                    caller,
                    rhs_ty: Some(&value_ty),
                },
                span,
            );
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
        let value = ReferenceField::Value.as_str();
        if let Some(reference) = self.written_reference(target) {
            let reference = js.call(
                self.runtime(RuntimeValue::AsRef),
                [self.compile_expr(reference)],
            );
            let held = self.temp("place");
            self.push(js.let_decl(&held, None, Some(reference), true));
            return Some(self.member_place(&held, value));
        }
        if let ExpressionKind::Deref(reference) = &target.kind
            && matches!(
                &reference.ty,
                Type::Reference { mutable: true, pointee } if self.reference_is_boxed(pointee)
            )
        {
            let held = self.held_base(self.compile_expr(reference), &reference.ty);
            return Some(self.member_place(&held, value));
        }
        if let ExpressionKind::Index {
            base,
            index,
            proof: _,
            mutable,
            caller,
        } = &target.kind
        {
            if (self.unchecked() || !self.needs_drop(&target.ty))
                && !mutable.as_deref().is_some_and(|proof| {
                    matches!(
                        proof.source,
                        ProofSource::Local(_)
                            | ProofSource::EnclosingBound { .. }
                            | ProofSource::AssociatedTypeBound { .. }
                    )
                })
                && matches!(index.ty.peel_references(), Type::Int(IntType::Usize))
                && matches!(
                    base.ty.peel_references(),
                    Type::Array { .. } | Type::Std(StdType::Vec, _)
                )
            {
                let held_array = self.held_base(self.compile_place(base), &base.ty);
                let idx_expr = self.runtime_index(self.compile_expr(index), &index.ty);
                let held_idx =
                    if is_constant(&idx_expr) || matches!(&idx_expr, JsExpression::Identifier(_)) {
                        None
                    } else {
                        let name = self.temp("idx");
                        self.push(js.let_decl(&name, None, Some(idx_expr), true));
                        Some(name)
                    };
                let idx_read = || match &held_idx {
                    Some(name) => js.ident(name),
                    None => self.runtime_index(self.compile_expr(index), &index.ty),
                };
                let read = if self.unchecked() {
                    js.as_type(
                        js.index(js.ident(&held_array), idx_read()),
                        self.compile_type(&target.ty),
                    )
                } else {
                    js.call(
                        self.runtime_member(RuntimeValue::Vec, VecMethod::Index.as_str()),
                        [js.ident(&held_array), idx_read()]
                            .into_iter()
                            .chain(self.handed_caller(*caller, target.span)),
                    )
                };
                let write = js.target_index(js.ident(&held_array), idx_read());
                return Some((read, write));
            }
            let reference =
                self.mutable_index_reference(mutable.as_deref(), base, index, *caller, target.span);
            let held = self.temp("index");
            self.push(js.let_decl(&held, None, Some(reference), true));
            return Some(self.member_place(&held, value));
        }
        if let ExpressionKind::Field {
            base,
            symbol,
            variant,
            field,
        } = &target.kind
        {
            let Some(key) = self.naming.fields.get(&(*symbol, *variant, *field)) else {
                self.error(span, "rydshift: assignment field has no output name");
                return None;
            };
            let holder = self.field_holder(self.compile_place(base), &base.ty, &target.ty)?;
            let held = match &holder {
                JsExpression::Identifier(identifier) => identifier.name.to_string(),
                _ => self.spill_holder(holder, &base.ty),
            };
            return Some(self.member_place(&held, key));
        }
        if let ExpressionKind::StdField { base, field } = &target.kind {
            let Some(member) = std_field_member(*field) else {
                return self.read_and_write(base, span);
            };
            let held = self.held_base(self.compile_place(base), &base.ty);
            return Some(self.member_place(&held, member));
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

    /// `held[key]`, to read and to write.
    fn member_place(&self, held: &str, key: &str) -> (JsExpression<'a>, AssignmentTarget<'a>) {
        let js = &self.js;
        (
            js.member(js.ident(held), key),
            js.target_member(js.ident(held), key),
        )
    }

    /// The name `base` is held under: its own when it is a variable, a temporary otherwise.
    fn held_base(&self, base: JsExpression<'a>, ty: &Type) -> String {
        match &base {
            JsExpression::Identifier(identifier) => identifier.name.to_string(),
            _ => self.spill("place", base, ty),
        }
    }
}

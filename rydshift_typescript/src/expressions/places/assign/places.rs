//! A place as an expression to read and a target to write, for a store that reads it first.

use oxc_ast::ast::{AssignmentTarget, Expression as JsExpression};
use rydshift_ir::call::ProofSource;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::TsCodegen;
use crate::expressions::properties::is_constant;
use crate::index_number;
use crate::runtime::RuntimeValue;
use crate::runtime::javascript::{ReferenceField, std_field_member};
use crate::runtime::vec::VecMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// A place as an expression to read and a target to write, with what the place is computed
    /// from evaluated once.
    pub(super) fn read_and_write(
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
            let holder = self.compile_place(base);
            let held = match &holder {
                JsExpression::Identifier(identifier) => identifier.name.to_string(),
                _ => self.spill("place", holder, &base.ty),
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
    pub(super) fn held_base(&self, base: JsExpression<'a>, ty: &Type) -> String {
        match &base {
            JsExpression::Identifier(identifier) => identifier.name.to_string(),
            _ => self.spill("place", base, ty),
        }
    }
}

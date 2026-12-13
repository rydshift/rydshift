//! Borrows of what generic code steps or hashes into, each the object the place holds, or the place
//! where what it holds is no object.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::adt::AdtKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::runtime::RuntimeValue;
use crate::{TsCodegen, index_number};

impl<'a> TsCodegen<'_, 'a> {
    /// A mutable borrow of `place`, of a type lent as itself (`lent_itself`).
    pub(super) fn lent_borrow(&self, place: &Expression, span: SpanId) -> JsExpression<'a> {
        if let ExpressionKind::Deref(inner) = &place.kind
            && matches!(&inner.ty, Type::Reference { mutable: true, .. })
        {
            return self.compile_expr(inner);
        }
        if let ExpressionKind::Field {
            base,
            symbol,
            variant,
            field,
        } = &place.kind
            && self
                .index
                .adt(*symbol)
                .and_then(|adt| adt.fields())
                .is_some_and(|fields| fields.kind == AdtKind::Struct)
            && let Some(key) = self.naming.fields.get(&(*symbol, *variant, *field))
            && let Some(holder) = self.field_holder(self.compile_place(base), &base.ty, &place.ty)
        {
            let key = key.parse::<u32>().map_or_else(
                |_| self.js.string(key),
                |position| self.js.number(f64::from(position)),
            );
            return self
                .js
                .call(self.runtime(RuntimeValue::LentField), [holder, key]);
        }
        if let ExpressionKind::TupleField { base, index } = &place.kind {
            return self.js.call(
                self.runtime(RuntimeValue::LentField),
                [
                    self.compile_place(base),
                    self.js.number(index_number(*index)),
                ],
            );
        }
        self.js.call(
            self.runtime(RuntimeValue::Lent),
            [self.boxed_mutable_borrow(place, span)],
        )
    }
}

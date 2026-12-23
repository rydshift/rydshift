//! The place an assignment writes to.

use rydshift_ir::call::ProofSource;
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::places::Keeping;

use super::super::Lowering;
use super::super::adts::VariantOf;
use super::super::expressions::{single, tuple_field};
use crate::calls::indexing::{Access, IndexSite};
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// The place `expression` names, as an assignment's target.
    pub(crate) fn place(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(standing) = self.standing_for(expression) {
            return Some(standing.value.clone());
        }
        let span = expression.span;
        if let ExpressionKind::Temporary {
            value,
            local,
            scope,
        } = &expression.kind
        {
            if self.module.has_glue(&value.ty, span)? {
                return self.glue_temporary(value, *local, scope, span, out);
            }
            let (name, ty, held) = self.temporary(value, *local, span, out)?;
            out.push(Statement::Var {
                name: name.clone(),
                ty: Some(ty),
                value: Some(held),
            });
            return Some(SwiftExpression::Name(name));
        }
        match expression.place_step() {
            Some(PlaceStep::Local(local)) => Some(self.local_read(self.local(local, span)?)),
            Some(PlaceStep::Field(base)) => {
                if let ExpressionKind::TupleField { index, .. } = &expression.kind {
                    let single = single(&base.ty);
                    return Some(tuple_field(self.place(base, out)?, *index, single));
                }
                let ExpressionKind::Field {
                    symbol,
                    variant,
                    field,
                    ..
                } = &expression.kind
                else {
                    self.module
                        .error(span, "rydshift: a field step of what is no field");
                    return None;
                };
                let member = self.field_member(*symbol, *variant, *field, span)?;
                let read = self.place(base, out)?.member(&member);
                self.field_place(
                    read,
                    VariantOf {
                        symbol: *symbol,
                        variant: *variant,
                    },
                    *field,
                    &base.ty,
                    span,
                )
            }
            Some(PlaceStep::StdField(_)) => self.std_field_place(expression, out),
            Some(PlaceStep::Index { base, index }) => {
                // A trait object of `IndexMut` lends the place, by the impl its vtable holds.
                if let ExpressionKind::Index {
                    caller,
                    mutable: Some(mutable),
                    ..
                } = &expression.kind
                    && matches!(mutable.source, ProofSource::Vtable { .. })
                {
                    return self.object_indexed(
                        IndexSite {
                            base,
                            index,
                            caller: *caller,
                        },
                        Access::Write,
                        mutable,
                        span,
                        out,
                    );
                }
                let (caller, proof) =
                    if let ExpressionKind::Index { caller, proof, .. } = &expression.kind {
                        (*caller, Some(&**proof))
                    } else {
                        (None, None)
                    };
                self.indexed(
                    IndexSite {
                        base,
                        index,
                        caller,
                    },
                    Access::Write,
                    proof,
                    span,
                    out,
                )
            }
            Some(PlaceStep::Deref(inner)) => self.dereferenced_place(inner, span, out),
            Some(PlaceStep::Copy(operand)) => self.place(operand, out),
            None if let ExpressionKind::Static(symbol) | ExpressionKind::StaticMut(symbol) =
                expression.kind =>
            {
                self.constant_path(symbol, span)
            }
            // A value borrowed where it is made, as `&mut Some(..)` is, lives in a variable of its
            // own until the statement ends, which only one without glue can do unseen.
            None if !self.module.has_glue(&expression.ty, span)? => {
                // A slice that keeps its place is held as its view, which one made here has none in.
                let held = if self.module.held_reference(&expression.ty) {
                    self.unread_in(std::slice::from_ref(expression), |lowering| {
                        lowering.addressed(expression, Keeping::Elsewhere, out)
                    })?
                } else {
                    self.value(expression, out)?
                };
                let name = self.fresh("borrowed");
                out.push(Statement::Var {
                    name: name.clone(),
                    ty: Some(self.ty(&expression.ty, span)?),
                    value: Some(held),
                });
                Some(SwiftExpression::Name(name))
            }
            None => {
                self.module
                    .error(span, "rydshift: an assignment to a value that is no place");
                None
            }
        }
    }
}

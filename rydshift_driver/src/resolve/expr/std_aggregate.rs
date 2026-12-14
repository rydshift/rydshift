//! A literal of a standard struct, its fields put in the order the struct declares them where
//! they are written in another, or where a base gives the rest: Rust evaluates each field in the
//! order it is written, and the base after them.

use rustc_middle::thir::{AdtExpr, AdtExprBase, ExprId, ExprKind};
use rustc_middle::ty::Ty;
use rustc_span::Span;
use rydshift_ir::body::Statement;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::pattern::{BindingRead, Pattern};

use super::super::body::BodyResolver;
use super::aggregate::FieldFailure;

/// The fields of a standard struct's literal in the order it declares them, after what binds
/// each written out of that order, in the order it is written.
pub(super) struct Ordered {
    pub(super) statements: Vec<Statement>,
    pub(super) fields: Vec<Expression>,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The fields of `adt`, a literal of the standard struct `ty`, in their declared order.
    pub(super) fn declared_order(
        &mut self,
        adt: &AdtExpr<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Result<Ordered, FieldFailure> {
        let declared = adt.adt_def.variant(adt.variant_index).fields.len();
        let written_in_order = matches!(adt.base, AdtExprBase::None)
            && adt.fields.len() == declared
            && adt
                .fields
                .iter()
                .enumerate()
                .all(|(index, field)| field.name.as_usize() == index);
        if written_in_order {
            return Ok(Ordered {
                statements: Vec::new(),
                fields: adt
                    .fields
                    .iter()
                    .map(|field| self.expr(field.expr))
                    .collect(),
            });
        }
        let mut statements = Vec::new();
        let mut held: Vec<Option<Expression>> = vec![None; declared];
        for field in adt.fields.iter() {
            let value = self.expr(field.expr);
            let read = self.bound("field", value, span, &mut statements);
            if let Some(slot) = held.get_mut(field.name.as_usize()) {
                *slot = Some(read);
            }
        }
        let base = match &adt.base {
            AdtExprBase::None => None,
            AdtExprBase::Base(update) => Some((
                self.update_base(update.base, span, &mut statements),
                &update.field_types,
            )),
            AdtExprBase::DefaultFields(_) => {
                return Err(FieldFailure::Unsupported(
                    "a struct literal with default fields",
                ));
            }
        };
        let mut fields = Vec::with_capacity(declared);
        for (index, slot) in held.into_iter().enumerate() {
            if let Some(read) = slot {
                fields.push(read);
                continue;
            }
            let Some((base, field_types)) = &base else {
                return Err(FieldFailure::Unsupported(
                    "a struct literal without one of its fields",
                ));
            };
            let Some(field_ty) = field_types.get(index).copied() else {
                return Err(FieldFailure::Unsupported(
                    "a struct update of a field the struct does not declare",
                ));
            };
            let kind =
                self.field_access(ty, base.clone(), adt.variant_index.as_usize(), index, span)?;
            let read = Expression {
                kind,
                ty: self.ty(field_ty, span),
                span: self.resolver.span(span),
            };
            fields.push(if self.type_is_copy(field_ty) {
                Expression {
                    ty: read.ty.clone(),
                    span: read.span,
                    kind: ExpressionKind::Copy {
                        operand: Box::new(read),
                        bound_parts: self.copy_bound_parts(field_ty, span),
                    },
                }
            } else {
                read
            });
        }
        Ok(Ordered { statements, fields })
    }

    /// `value` bound to a local of its own called `name`, by a statement pushed onto `statements`,
    /// and the local read back.
    pub(in crate::resolve) fn bound(
        &mut self,
        name: &str,
        value: Expression,
        span: Span,
        statements: &mut Vec<Statement>,
    ) -> Expression {
        let ty = value.ty.clone();
        let at = value.span;
        let local = self.declare(None, name, ty.clone(), false, span);
        statements.push(Statement::Let {
            pattern: Pattern::Binding {
                local,
                read: BindingRead::Move,
            },
            initializer: Some(Box::new(value)),
            otherwise: None,
        });
        Expression {
            kind: ExpressionKind::Local(local),
            ty,
            span: at,
        }
    }

    /// The base of a struct update: a place of locals and their fields is read in place, so
    /// what the literal does not take stays there; any other value is bound first, as the
    /// temporary Rust holds it in.
    fn update_base(
        &mut self,
        base: ExprId,
        span: Span,
        statements: &mut Vec<Statement>,
    ) -> Expression {
        if self.plain_place(base) {
            return self.place_operand(base);
        }
        let value = self.expr(base);
        self.bound("field", value, span, statements)
    }

    /// Whether `id` is a local, a captured one, or a field of one, which reading has no effect.
    fn plain_place(&self, id: ExprId) -> bool {
        let id = self.unwrapped(id);
        match &self.thir[id].kind {
            ExprKind::VarRef { .. } | ExprKind::UpvarRef { .. } => true,
            ExprKind::Field { lhs, .. } => self.plain_place(*lhs),
            _ => false,
        }
    }
}

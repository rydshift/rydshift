//! Expressions as values.

use rydshift_ir::body::MoveSite;
use rydshift_ir::expression::ClosureKind;
use rydshift_ir::expression::{Expression, ExpressionKind, StdField};
use rydshift_ir::format::Piece;
use rydshift_ir::item::ConstantRead;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::adts::VariantOf;
use super::{Dest, Lowering};
use crate::calls::indexing::Access;
use crate::drops::drop_each;
use crate::runtime::{Runtime, panic_type};
use crate::swift::throws::{expression_throws, may_leave, may_throw};
use crate::swift::{Catch, Expression as SwiftExpression, Literal as SwiftLiteral, Statement};
use crate::types::yielded;

/// Whether an expression of `ty` has a value to hold, which `()` and `!` do not.
pub(super) fn holds_value(ty: &Type) -> bool {
    !matches!(ty, Type::Unit | Type::Never) && !matches!(ty, Type::Tuple(parts) if parts.is_empty())
}

impl<'ir> Lowering<'ir, '_> {
    /// `expression` as a Swift value, after the statements its evaluation needs.
    pub(crate) fn value(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        match &expression.kind {
            ExpressionKind::Literal(literal) => self.literal(literal, &expression.ty, span),
            ExpressionKind::Local(local) => {
                let name = self.local(*local, span)?;
                self.moved(*local, span, out);
                Some(SwiftExpression::Name(name))
            }
            ExpressionKind::Copy { operand, .. } => self.value(operand, out),
            // A shared reference is the value it refers to.
            ExpressionKind::Borrow {
                mutable: false,
                place,
            } => self.value(place, out),
            ExpressionKind::Deref(inner)
                if matches!(inner.ty, Type::Reference { mutable: false, .. }) =>
            {
                self.value(inner, out)
            }
            // A part moved out of a local leaves the local without it.
            ExpressionKind::TupleField { base, index } => {
                let single = single(&base.ty);
                let read = tuple_field(self.value(base, out)?, *index, single);
                self.mark_moved_parts(MoveSite::Evaluated(span), span, out)?;
                Some(read)
            }
            ExpressionKind::Binary {
                op,
                lhs,
                rhs,
                proof,
            } => self.binary(*op, lhs, rhs, proof.as_ref(), span, out),
            ExpressionKind::Unary { op, operand } => self.unary(*op, operand, span, out),
            ExpressionKind::Logical { op, lhs, rhs } => self.logical(*op, lhs, rhs, out),
            ExpressionKind::Call { call, arguments } => self.call(call, arguments, expression, out),
            ExpressionKind::Tuple(parts) => {
                let values = self.operands(parts.iter(), out)?;
                Some(match values.as_slice() {
                    [] => SwiftExpression::Tuple(Vec::new()),
                    [_] => Runtime::Tuple1.value().call(values),
                    _ => SwiftExpression::Tuple(values),
                })
            }
            ExpressionKind::Array(elements) => {
                Some(SwiftExpression::Array(self.operands(elements.iter(), out)?))
            }
            ExpressionKind::FormatArguments {
                template,
                arguments,
            } => {
                let arguments = self.value(arguments, out)?;
                let pieces = template.iter().map(piece).collect();
                Some(
                    Runtime::Arguments
                        .value()
                        .call(vec![SwiftExpression::Array(pieces), arguments]),
                )
            }
            // A temporary read as a value is a constant; one reached as a place, a variable.
            ExpressionKind::Temporary {
                value,
                local,
                scope,
            } => {
                if self.module.has_glue(&value.ty, span)? {
                    return self.glue_temporary(value, *local, scope, span, out);
                }
                let (name, ty, held) = self.temporary(value, *local, span, out)?;
                out.push(Statement::Let {
                    name: name.clone(),
                    ty: Some(ty),
                    value: Some(held),
                });
                Some(SwiftExpression::Name(name))
            }
            ExpressionKind::Block(_)
            | ExpressionKind::If { .. }
            | ExpressionKind::Loop { .. }
            | ExpressionKind::For { .. }
            | ExpressionKind::Labelled { .. }
            | ExpressionKind::Break { .. }
            | ExpressionKind::Continue { .. }
            | ExpressionKind::Return(_)
            | ExpressionKind::Scope { .. }
            | ExpressionKind::Match { .. }
            | ExpressionKind::Assign { .. }
            | ExpressionKind::AssignOp { .. } => self.held(expression, out),
            ExpressionKind::Borrow {
                mutable: true,
                place,
            } => self.mutable_borrow(place, span, out),
            ExpressionKind::Deref(inner) => self.dereference(inner, span, out),
            ExpressionKind::Function(call) => self.function_value(call, span),
            ExpressionKind::Item(symbol) => self.named_function(*symbol, span),
            ExpressionKind::TraitFunction { method, proof, own } => {
                self.trait_function_value(*method, proof, own, span)
            }
            ExpressionKind::Constructor {
                symbol, variant, ..
            } => self.constructor_value(
                VariantOf {
                    symbol: *symbol,
                    variant: *variant,
                },
                &expression.ty,
                span,
            ),
            ExpressionKind::Static(symbol) | ExpressionKind::StaticMut(symbol) => {
                self.constant_path(*symbol, span)
            }
            ExpressionKind::Constant {
                symbol,
                read,
                proof: None,
                ..
            } => {
                let path = self.constant_path(*symbol, span)?;
                Some(match read {
                    ConstantRead::Fresh => path.call(Vec::new()).tried(),
                    ConstantRead::Shared | ConstantRead::Copied => path,
                })
            }
            ExpressionKind::Constant { proof: Some(_), .. } => self
                .module
                .unsupported(Some(span), "a constant of a trait's impl"),
            ExpressionKind::Cast(operand) => self.cast(operand, &expression.ty, span, out),
            ExpressionKind::Coerce { kind, operand } => {
                self.coerce(kind, operand, &expression.ty, span, out)
            }
            ExpressionKind::Let { .. } => self.module.unsupported(Some(span), "`if let`"),
            ExpressionKind::CallValue {
                callee,
                arguments,
                receiver,
            } => self.call_value(callee, arguments, *receiver, &expression.ty, span, out),
            ExpressionKind::Closure {
                kind: ClosureKind::Function,
                params,
                body,
                captures,
                ..
            } => self.closure(params, body, captures, &expression.ty, span, out),
            ExpressionKind::Closure {
                kind: ClosureKind::Coroutine,
                params,
                body,
                captures,
                ..
            } => self.coroutine(params, body, captures, &expression.ty, span, out),
            ExpressionKind::Yield(value) => self.suspended(value, &expression.ty, span, out),
            ExpressionKind::Try {
                operand,
                returns,
                error_conversion,
            } => self.try_value(operand, *returns, error_conversion.as_ref(), span, out),
            ExpressionKind::Repeat {
                value,
                length,
                each,
                ..
            } => self.repeat(value, length, *each, span, out),
            ExpressionKind::Field {
                base,
                symbol,
                variant,
                field,
            } => {
                let member = self.field_member(*symbol, *variant, *field, span)?;
                let read = self.value(base, out)?.member(&member);
                self.mark_moved_parts(MoveSite::Evaluated(span), span, out)?;
                Some(read)
            }
            ExpressionKind::StdField {
                base,
                field: field @ (StdField::RangeStart | StdField::RangeEnd),
            } => {
                let member = if *field == StdField::RangeStart {
                    "start"
                } else {
                    "end"
                };
                Some(self.value(base, out)?.member(member))
            }
            ExpressionKind::StdField {
                field: StdField::ReverseValue,
                ..
            } => self
                .module
                .unsupported(Some(span), "a field of the standard library's"),
            ExpressionKind::Index { base, index, .. } => {
                self.indexed(base, index, Access::Read, span, out)
            }
            // A range of integers is the runtime's, which is its own iterator.
            ExpressionKind::Range { start, end } if yielded(&expression.ty).is_some() => {
                let ends = self.operands([start.as_ref(), end.as_ref()].into_iter(), out)?;
                Some(SwiftExpression::TypeName(self.ty(&expression.ty, span)?).call(ends))
            }
            ExpressionKind::Range { .. } => self.module.unsupported(Some(span), "a range"),
            ExpressionKind::Adt {
                symbol,
                variant,
                fields,
                base,
                ..
            } => self.construct(
                VariantOf {
                    symbol: *symbol,
                    variant: *variant,
                },
                fields,
                base.as_deref(),
                &expression.ty,
                span,
                out,
            ),
            ExpressionKind::StdAdt {
                constructor,
                fields,
                ..
            } => self.construct_std(constructor, fields, &expression.ty, span, out),
            ExpressionKind::IntegerCrossing { value, .. } => self.value(value, out),
        }
    }

    /// An expression that is a statement in Swift, held in a variable of its own where it has a
    /// value.
    fn held(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !holds_value(&expression.ty) {
            self.lower_into(expression, &Dest::Discard, out)?;
            return Some(SwiftExpression::Tuple(Vec::new()));
        }
        let ty = self.named_ty(&expression.ty, expression.span)?;
        let name = self.fresh("value");
        out.push(Statement::Var {
            name: name.clone(),
            ty: Some(ty),
            value: None,
        });
        self.lower_into(
            expression,
            &Dest::Assign(SwiftExpression::Name(name.clone())),
            out,
        )?;
        Some(SwiftExpression::Name(name))
    }

    /// The values of `operands`, in Rust's order: one whose evaluation needs statements has
    /// each before it held first, so those statements cannot change them.
    pub(crate) fn operands(
        &mut self,
        operands: impl Iterator<Item = &'ir Expression>,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let mut values: Vec<SwiftExpression> = Vec::new();
        // Each operand before that owns a value with a destructor, by its position.
        let mut owned: Vec<(usize, &'ir Type, SpanId)> = Vec::new();
        for operand in operands {
            let mut needed = Vec::new();
            let mut value = self.value(operand, &mut needed);
            // A later operand that panics, in its statements or its value, drops what the ones
            // before it own as the panic unwinds, as Rust drops the temporaries of an expression
            // it leaves.
            let unwinds = !owned.is_empty()
                && (may_throw(&needed) || value.as_ref().is_some_and(expression_throws));
            if !needed.is_empty() || unwinds {
                for earlier in &mut values {
                    if !self.settled(earlier) {
                        *earlier = self.spill(earlier.clone(), out);
                    }
                }
            }
            // An operand that leaves early drops what the ones before it own, which is not
            // generated.
            if !owned.is_empty() && may_leave(&needed) {
                return self.module.unsupported(
                    Some(operand.span),
                    "an operand that leaves early while one before it holds a value with a destructor",
                );
            }
            if unwinds {
                value = Some(self.unwinding_owned(value?, operand, needed, &values, &owned, out)?);
            } else {
                out.extend(needed);
            }
            if self.module.has_glue(&operand.ty, operand.span)? {
                owned.push((values.len(), &operand.ty, operand.span));
            }
            values.push(value?);
        }
        Some(values)
    }

    /// `value`, `operand`'s, which `needed` computes, held in a variable of its own: `needed` runs
    /// where a panic drops each of `owned`, the operands of `values` before it that own a value.
    fn unwinding_owned(
        &mut self,
        value: SwiftExpression,
        operand: &'ir Expression,
        mut needed: Vec<Statement>,
        values: &[SwiftExpression],
        owned: &[(usize, &'ir Type, SpanId)],
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let name = self.fresh("value");
        out.push(Statement::Var {
            name: name.clone(),
            ty: Some(self.named_ty(&operand.ty, operand.span)?),
            value: None,
        });
        needed.push(Statement::Assign {
            target: SwiftExpression::Name(name.clone()),
            value,
        });
        let mut dropped = Vec::new();
        for (index, ty, span) in owned.iter().rev() {
            let Some(earlier) = values.get(*index) else {
                self.module
                    .error(*span, "rydshift: an operand owned before it was held");
                return None;
            };
            dropped.push(self.module.drop_value(ty, earlier.clone(), *span)?);
        }
        let panic = self.fresh("panic");
        out.push(Statement::Do {
            label: None,
            body: needed,
            catch: Some(Catch {
                name: panic.clone(),
                thrown: panic_type(),
                body: self.unwinding_catch(&panic, drop_each(dropped)),
            }),
        });
        Some(SwiftExpression::Name(name))
    }
}

/// Whether `ty` is a tuple of one field, which Swift has no tuple for.
pub(super) fn single(ty: &Type) -> bool {
    matches!(ty, Type::Tuple(parts) if parts.len() == 1)
}

/// The field `index` of a tuple, which is `_0` of the runtime's `Tuple1` for a tuple of one.
pub(super) fn tuple_field(base: SwiftExpression, index: usize, single: bool) -> SwiftExpression {
    if single {
        base.member("_0")
    } else {
        base.member(&index.to_string())
    }
}

/// A part of a template as the runtime's `Piece`.
fn piece(piece: &Piece) -> SwiftExpression {
    match piece {
        Piece::Literal(text) => {
            Runtime::Piece
                .value()
                .member("literal")
                .call(vec![SwiftExpression::Literal(SwiftLiteral::String(
                    text.clone(),
                ))])
        }
        Piece::Placeholder(placeholder) => crate::calls::fmt::placeholder(placeholder),
    }
}

//! Expressions as values.

use rydshift_ir::body::MoveSite;
use rydshift_ir::expression::ClosureKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::format::Piece;
use rydshift_ir::item::ConstantRead;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::adts::VariantOf;
use super::closures::ClosureParts;
use super::operators::BinaryOperation;
use super::{Dest, Lowering};
use crate::calls::indexing::{Access, IndexSite};
use crate::generics::values::TraitFunctionValue;
use crate::items::constants::static_place_name;
use crate::items::inout::passed_directly;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Literal as SwiftLiteral, Statement};

/// Whether an expression of `ty` has a value to hold, which `()` and `!` do not.
pub(super) fn holds_value(ty: &Type) -> bool {
    !matches!(ty, Type::Unit | Type::Never) && !matches!(ty, Type::Tuple(parts) if parts.is_empty())
}

impl<'ir> Lowering<'ir, '_> {
    /// `expression` as a Swift value, after the statements its evaluation needs.
    /// `expression`'s value as it is stored: an addressed reference's `MutRef` where it is kept
    /// as one (`addressed_references.rs`).
    pub(crate) fn stored_value(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        match &expression.kind {
            ExpressionKind::Literal(literal) => self.literal(literal, &expression.ty, span),
            // A `&mut` bound as the place it borrows is that place: an object of the runtime's
            // or a slice's window is the reference itself, and any other place is lent.
            ExpressionKind::Local(local) if let Some(place) = self.inout_alias(*local) => {
                if let Type::Reference {
                    mutable: true,
                    pointee,
                } = &expression.ty
                    && !passed_directly(pointee)
                {
                    self.place_reference(place, pointee, span)
                } else {
                    Some(place)
                }
            }
            ExpressionKind::Local(local) => {
                let name = self.local(*local, span)?;
                self.moved(*local, span, out);
                Some(self.local_read(name))
            }
            ExpressionKind::Copy {
                operand,
                bound_parts,
            } => self.copied(operand, bound_parts, span, out),
            // A shared reference is the value it refers to, or where it is one the `MutRef` of
            // what it refers to.
            ExpressionKind::Borrow {
                mutable: false,
                place,
            } => self.held_operand(place, out),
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
                caller,
            } => self.own_caller(|lowering| {
                let operation = BinaryOperation {
                    op: *op,
                    lhs,
                    rhs,
                    proof: proof.as_deref(),
                    caller: *caller,
                };
                lowering.binary(operation, span, out)
            }),
            ExpressionKind::Unary {
                op,
                operand,
                caller,
            } => self.own_caller(|lowering| lowering.unary(*op, operand, *caller, span, out)),
            ExpressionKind::Logical { op, lhs, rhs } => self.logical(*op, lhs, rhs, out),
            ExpressionKind::Call { call, arguments } => {
                let called = self.call(call, arguments, expression, out)?;
                self.framed_call(called, expression)
            }
            ExpressionKind::Tuple(parts) => {
                self.keep_held(parts.iter());
                let values = self.operands(parts.iter(), out)?;
                Some(match values.as_slice() {
                    [] => SwiftExpression::Tuple(Vec::new()),
                    [_] => Runtime::Tuple1.value().call(values),
                    _ => SwiftExpression::Tuple(values),
                })
            }
            ExpressionKind::Array(elements) => {
                self.keep_held(elements.iter());
                let mut values = self.operands(elements.iter(), out)?;
                if let Type::Array { element, .. } = &expression.ty {
                    for value in &mut values {
                        *value = self.closure_held(value.clone(), element, span, out)?;
                    }
                }
                Some(SwiftExpression::Array(values))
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
            ExpressionKind::Computed { key, .. } => {
                self.module.computed_read(expression, key, span)
            }
            ExpressionKind::Borrow {
                mutable: true,
                place,
            } => {
                if self.module.addressed_pointee(&place.ty)
                    && let Some(placed) = self
                        .placed_guarded_part(expression, place, out)
                        .or_else(|| self.placed_place(place, out))
                {
                    return placed;
                }
                let made = self.mutable_borrow(place, span, out)?;
                Some(self.placed_mutable_borrow(made, expression, place))
            }
            ExpressionKind::Deref(inner) => self.dereference(inner, span, out),
            ExpressionKind::Function(call) => self.function_value(call, &expression.ty, span),
            ExpressionKind::Item(symbol) => self.named_function(*symbol, span),
            ExpressionKind::TraitFunction {
                method,
                proof,
                own,
                caller,
            } => self.trait_function_value(
                TraitFunctionValue {
                    method: *method,
                    proof,
                    own,
                    caller: *caller,
                },
                &expression.ty,
                span,
            ),
            ExpressionKind::Constructor {
                symbol,
                variant,
                destructor,
            } => self.constructor_value(
                VariantOf {
                    symbol: *symbol,
                    variant: *variant,
                },
                destructor,
                &expression.ty,
                span,
            ),
            // A static whose address the crate reads is read through its place.
            ExpressionKind::Static(symbol) if self.module.held_reference(&expression.ty) => {
                let context = self.module.context;
                let mut path = context.index.path(context.krate, *symbol)?;
                let last = path.last_mut()?;
                *last = static_place_name(*symbol);
                SwiftExpression::qualified(&path)
            }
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
            ExpressionKind::Constant {
                symbol,
                proof: Some(proof),
                ..
            } => self.module.trait_constant(*symbol, proof, span),
            ExpressionKind::Cast(operand) => self.cast(operand, &expression.ty, span, out),
            ExpressionKind::Coerce { kind, operand } => {
                self.coerce(kind, operand, &expression.ty, span, out)
            }
            ExpressionKind::Let { .. } => {
                self.module.error(
                    span,
                    "rydshift: an `if let` condition reached value lowering after pattern lowering",
                );
                None
            }
            // A callable takes an addressed reference as its `MutRef`, as its type writes it.
            ExpressionKind::CallValue {
                callee, arguments, ..
            } => {
                let kept = self.callable_operands(callee, arguments);
                let call = |lowering: &mut Self| {
                    lowering.keeping(kept, |lowering| lowering.call_value(expression, span, out))
                };
                // What an island calls the program's callables with was refused where it was
                // handed them.
                if self.forwarding {
                    self.unread_in(arguments, call)
                } else {
                    call(self)
                }
            }
            // One a clone makes again is made by a function of what it takes.
            ExpressionKind::Closure {
                kind:
                    ClosureKind::Function | ClosureKind::StandardFunction | ClosureKind::AsyncFunction,
                clone: Some(_),
                ..
            } => self.remade_closure(expression, out),
            ExpressionKind::Closure {
                kind:
                    kind @ (ClosureKind::Function
                    | ClosureKind::StandardFunction
                    | ClosureKind::AsyncFunction),
                params,
                body,
                captures,
                lent,
                clone: None,
                ..
            } => self.closure(
                ClosureParts {
                    kind: *kind,
                    params,
                    body,
                    captures,
                    lent,
                },
                &expression.ty,
                span,
                out,
            ),
            ExpressionKind::Closure {
                kind: ClosureKind::Coroutine { .. },
                ..
            } => self.coroutine(expression, span, out),
            ExpressionKind::Yield(value) => self.suspended(value, &expression.ty, span, out),
            ExpressionKind::Try {
                operand,
                returns,
                error_conversion,
            } => self.try_value(operand, *returns, error_conversion.as_deref(), span, out),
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
                self.field_given_back(
                    read,
                    VariantOf {
                        symbol: *symbol,
                        variant: *variant,
                    },
                    *field,
                    &base.ty,
                    span,
                    out,
                )
            }
            ExpressionKind::StdField { base, field } => self.std_field(base, *field, span, out),
            ExpressionKind::Index {
                base,
                index,
                caller,
                proof,
                ..
            } => self.indexed(
                IndexSite {
                    base,
                    index,
                    caller: *caller,
                },
                Access::Read,
                Some(proof),
                span,
                out,
            ),
            // A range of integers or `char`s is the runtime's iterator, and of anything else a
            // value; each is made of its ends.
            ExpressionKind::Range { start, end } => {
                let ends = self.operands([start.as_ref(), end.as_ref()].into_iter(), out)?;
                Some(SwiftExpression::TypeName(self.ty(&expression.ty, span)?).call(ends))
            }
            ExpressionKind::Adt { .. } => self.construct(expression, out),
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
        let ty = self.ty(&expression.ty, expression.span)?;
        let name = self.fresh("value");
        if ty.holds_opaque() {
            let mut body = Vec::new();
            // What follows the value never runs: it returns.
            let _ = self.lower_into(expression, &Dest::Return, &mut body);
            let value = SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: ty,
                body,
            }
            .call(Vec::new())
            .tried();
            out.push(Statement::Let {
                name: name.clone(),
                ty: None,
                value: Some(value),
            });
            return Some(SwiftExpression::Name(name));
        }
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
}

/// Whether `ty` is a tuple of one field, which Swift has no tuple for.
pub(super) fn single(ty: &Type) -> bool {
    matches!(ty, Type::Tuple(parts) if parts.len() == 1)
}

/// The field `index` of a tuple, which is `_0` of the runtime's `Tuple1` for a tuple of one.
pub(crate) fn tuple_field(base: SwiftExpression, index: usize, single: bool) -> SwiftExpression {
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

impl Lowering<'_, '_> {
    /// `value`, of `ty`, held in a constant of its type where it is a closure: Swift's compiler
    /// crashes on a closure that throws `Panic` handed straight to where a generic type is.
    pub(crate) fn closure_held(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !matches!(value, SwiftExpression::Closure { .. }) {
            return Some(value);
        }
        let name = self.fresh("closure");
        out.push(Statement::Let {
            name: name.clone(),
            ty: Some(self.ty(ty, span)?),
            value: Some(value),
        });
        Some(SwiftExpression::name(&name))
    }
}

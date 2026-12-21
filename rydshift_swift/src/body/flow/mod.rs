//! Where control goes: blocks' values, `if`s, loops, `break`s, `return`s and assignments.

mod places;

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::Keeping;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::expressions::holds_value;
use super::loops::Looped;
use super::references::without_copy;
use super::{Dest, Lowering, Target};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// Lowers `expression` so its value goes to `dest`.
    pub(crate) fn lower_into(
        &mut self,
        expression: &'ir Expression,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let span = expression.span;
        match &expression.kind {
            ExpressionKind::Block(block) => self.block(block, dest, out),
            ExpressionKind::Scope { scope, value } => self.scoped(*scope, value, dest, out),
            ExpressionKind::If {
                scope,
                condition,
                then,
                otherwise,
            } => self.lower_if(*scope, condition, then, otherwise.as_deref(), dest, out),
            ExpressionKind::Match { scrutinee, arms } => {
                self.lower_match(scrutinee, arms, dest, out)
            }
            ExpressionKind::For {
                id,
                item,
                iterable,
                body,
                iterator,
            } => {
                let looped = Looped {
                    id: *id,
                    item,
                    iterable,
                    body,
                    iterator: iterator.as_deref(),
                    span,
                };
                self.for_loop(looped, out)?;
                self.deliver(SwiftExpression::Tuple(Vec::new()), &Type::Unit, dest, out)
            }
            ExpressionKind::Loop { id, body, .. } => {
                let label = self.label();
                self.targets.insert(
                    *id,
                    Target {
                        label: label.clone(),
                        value: dest.clone(),
                        broken: false,
                        depth: self.drop_depth(),
                    },
                );
                let mut statements = Vec::new();
                // What the body gives is dropped as the loop goes round.
                let _ = self.lower_into(body, &Dest::Discard, &mut statements);
                out.push(Statement::Loop {
                    label: Some(label),
                    body: statements,
                });
                // A loop that nothing breaks never ends.
                self.targets
                    .get(id)
                    .filter(|target| target.broken)
                    .map(|_| ())
            }
            ExpressionKind::Labelled { id, body } => {
                let label = self.label();
                self.targets.insert(
                    *id,
                    Target {
                        label: label.clone(),
                        value: dest.clone(),
                        broken: false,
                        depth: self.drop_depth(),
                    },
                );
                let mut statements = Vec::new();
                let flows = self.lower_into(body, dest, &mut statements);
                out.push(Statement::Do {
                    label: Some(label),
                    body: statements,
                    catch: None,
                });
                let broken = self.targets.get(id).is_some_and(|target| target.broken);
                flows.or(broken.then_some(()))
            }
            ExpressionKind::Break { target, value } => {
                let Some(Target {
                    label,
                    value: target_dest,
                    depth,
                    ..
                }) = self.targets.get(target)
                else {
                    self.module
                        .error(span, "rydshift: a `break` out of nothing the body holds");
                    return None;
                };
                let (label, target_dest, depth) = (label.clone(), target_dest.clone(), *depth);
                match value {
                    Some(value) => self.lower_into(value, &target_dest, out)?,
                    None => self.deliver(
                        SwiftExpression::Tuple(Vec::new()),
                        &Type::Unit,
                        &target_dest,
                        out,
                    )?,
                }
                if let Some(target) = self.targets.get_mut(target) {
                    target.broken = true;
                }
                let exits = self.exits(depth)?;
                out.extend(exits);
                out.push(Statement::Break(Some(label)));
                None
            }
            ExpressionKind::Continue { target } => {
                let Some(Target { label, depth, .. }) = self.targets.get(target) else {
                    self.module
                        .error(span, "rydshift: a `continue` of nothing the body holds");
                    return None;
                };
                let (label, depth) = (label.clone(), *depth);
                let exits = self.exits(depth)?;
                out.extend(exits);
                out.push(Statement::Continue(Some(label)));
                None
            }
            ExpressionKind::Return(value) => {
                match value {
                    Some(value) => self.lower_into(value, &Dest::Return, out)?,
                    None => self.returning(None, out)?,
                }
                None
            }
            // A local that keeps an addressed reference is given the `MutRef` of its new place.
            ExpressionKind::Assign { target, value }
                if let ExpressionKind::Local(local) = &without_copy(unscoped(target)).kind
                    && self.holds_addressed(unscoped(target)) =>
            {
                let kept = self.addressed(value, Keeping::Local(*local), out)?;
                let name = self.local(*local, span)?;
                out.push(Statement::Assign {
                    target: SwiftExpression::Name(name),
                    value: kept,
                });
                self.deliver(SwiftExpression::Tuple(Vec::new()), &Type::Unit, dest, out)
            }
            ExpressionKind::Assign { target, value } => {
                let target = scoped_local(target);
                // Rust evaluates what is assigned before the place it goes to. A place of an
                // addressed reference holds its `MutRef`, but a local that holds the value.
                let valued_local = matches!(&without_copy(target).kind,
                    ExpressionKind::Local(local) if self.valued.contains(local));
                let value = if valued_local {
                    self.value(value, out)?
                } else {
                    self.held_operand(value, out)?
                };
                let value = if self.settled(&value) {
                    value
                } else {
                    self.spill_typed(value, &target.ty, span, out)?
                };
                if self.module.has_glue(&target.ty, span)? {
                    self.assign_dropping(target, value, span, out)?;
                    return self.deliver(
                        SwiftExpression::Tuple(Vec::new()),
                        &Type::Unit,
                        dest,
                        out,
                    );
                }
                if let Some(storage) = self.kept_storage(target) {
                    let value = if self.settled(&value) {
                        value
                    } else {
                        self.spill(value, out)
                    };
                    let place = self.place(target, out)?;
                    let stored = self.store_kept(target, (place, value), storage, span)?;
                    out.extend(stored);
                    return self.deliver(
                        SwiftExpression::Tuple(Vec::new()),
                        &Type::Unit,
                        dest,
                        out,
                    );
                }
                let written = match self.written_object(target, span, out)? {
                    Some(object) => Statement::Assign {
                        target: SwiftExpression::name("_"),
                        value: object.member("replace").call_labelled("with", value),
                    },
                    // A local declared without its value is given one whole as the optional
                    // that holds it.
                    None => Statement::Assign {
                        target: match self.unset_local(target) {
                            Some(unset) => unset,
                            None => self.place(target, out)?,
                        },
                        value,
                    },
                };
                out.push(written);
                self.deliver(SwiftExpression::Tuple(Vec::new()), &Type::Unit, dest, out)
            }
            ExpressionKind::AssignOp {
                op,
                target,
                value,
                caller,
            } => {
                self.own_caller(|lowering| {
                    lowering.compound_assign(*op, target, value, *caller, span, out)
                })?;
                self.deliver(SwiftExpression::Tuple(Vec::new()), &Type::Unit, dest, out)
            }
            // A tuple whose value goes nowhere is its parts, each evaluated for its effects in
            // order; one with glue keeps its parts until the statement ends.
            ExpressionKind::Tuple(parts)
                if matches!(dest, Dest::Discard)
                    && !self.module.has_glue(&expression.ty, span)? =>
            {
                for part in parts {
                    self.lower_into(part, &Dest::Discard, out)?;
                }
                Some(())
            }
            ExpressionKind::Literal(_)
            | ExpressionKind::Computed { .. }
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
            | ExpressionKind::Copy { .. }
            | ExpressionKind::Binary { .. }
            | ExpressionKind::Logical { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::Call { .. }
            | ExpressionKind::CallValue { .. }
            | ExpressionKind::Closure { .. }
            | ExpressionKind::Yield(_)
            | ExpressionKind::Try { .. }
            | ExpressionKind::Temporary { .. }
            | ExpressionKind::Borrow { .. }
            | ExpressionKind::Deref(_)
            | ExpressionKind::Tuple(_)
            | ExpressionKind::Array(_)
            | ExpressionKind::Repeat { .. }
            | ExpressionKind::Adt { .. }
            | ExpressionKind::StdAdt { .. }
            | ExpressionKind::TupleField { .. }
            | ExpressionKind::Field { .. }
            | ExpressionKind::StdField { .. }
            | ExpressionKind::Index { .. }
            | ExpressionKind::Range { .. }
            | ExpressionKind::FormatArguments { .. }
            | ExpressionKind::IntegerCrossing { .. } => {
                // A variable a block's value is put in is of its type, which holds an addressed
                // reference as its `MutRef`.
                let value = if matches!(dest, Dest::Return) && self.returns_addressed {
                    self.addressed(expression, Keeping::Elsewhere, out)
                } else if matches!(dest, Dest::Assign(_)) {
                    self.held_operand(expression, out)
                } else {
                    self.value(expression, out)
                };
                if matches!(expression.ty, Type::Never) {
                    if let Some(value) = value {
                        out.push(Statement::Expression(value));
                    }
                    return None;
                }
                self.deliver(value?, &expression.ty, dest, out)
            }
        }
    }

    /// Puts `value`, of `ty`, where `dest` says.
    pub(crate) fn deliver(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        // A variable read only to be discarded is read all the same, which Swift otherwise warns
        // was never used: what an `.await` is ready with, which a statement discards.
        let effectful = matches!(value, SwiftExpression::Name(_)) || value.calls();
        match dest {
            Dest::Discard => {
                if effectful {
                    out.push(discarded(value, ty));
                }
            }
            Dest::Return => {
                if holds_value(ty) {
                    self.returning(Some((value, ty)), out)?;
                } else {
                    if effectful {
                        out.push(discarded(value, ty));
                    }
                    self.returning(None, out)?;
                }
                return None;
            }
            Dest::Assign(target) => {
                if holds_value(ty) {
                    out.push(Statement::Assign {
                        target: target.clone(),
                        value,
                    });
                } else if effectful {
                    out.push(discarded(value, ty));
                }
            }
        }
        Some(())
    }

    /// The name, type and value of a temporary holding `value` as `local`.
    pub(super) fn temporary(
        &mut self,
        value: &'ir Expression,
        local: LocalId,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<(String, SwiftType, SwiftExpression)> {
        if self.module.has_glue(&value.ty, span)? {
            self.module.error(
                span,
                "rydshift: a temporary with a destructor reached glue-free lowering",
            );
            return None;
        }
        let held = self.value(value, out)?;
        let name = self.declare(local, span);
        let ty = self.ty(&value.ty, span)?;
        Some((name, ty, held))
    }
}

/// The statement that computes `value`, of `ty`, for its effects: a call of what holds no value as
/// itself, and anything else given to `_`, which Swift warns of where it is unused.
fn discarded(value: SwiftExpression, ty: &Type) -> Statement {
    let itself = matches!(
        value,
        SwiftExpression::Try { .. } | SwiftExpression::Call { .. } | SwiftExpression::Name(_)
    );
    if itself && !holds_value(ty) {
        Statement::Expression(value)
    } else {
        Statement::Assign {
            target: SwiftExpression::name("_"),
            value,
        }
    }
}

/// `expression` under the scopes around it.
fn unscoped(expression: &Expression) -> &Expression {
    if let ExpressionKind::Scope { value, .. } = &expression.kind {
        unscoped(value)
    } else {
        expression
    }
}

/// `target`, the place an assignment writes, as the local it is where scopes are all that is
/// around one, which a local declared without its value is given whole through.
fn scoped_local(target: &Expression) -> &Expression {
    let inner = unscoped(target);
    if matches!(inner.kind, ExpressionKind::Local(_)) {
        inner
    } else {
        target
    }
}
